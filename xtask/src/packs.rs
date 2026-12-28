use crate::Result;
use language_utils::language_pack::{
    LANGUAGE_DATA_CHUNK_SIZE, PackPart, course_from_directory_slug, language_data_chunk_count,
    language_data_chunk_len, pack_chunk_key, parse_hash_metadata,
};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};
use tiny_http::{Header, Method, Request, Response, Server};

#[derive(Default)]
pub struct Stats {
    pub downloads: Vec<(&'static str, u64)>,
    pub offline: bool,
    pub offline_downloads: usize,
}

pub struct PackServer {
    pub url: String,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<Result<Stats>>>,
}

struct Object {
    part: &'static str,
    path: PathBuf,
    start: u64,
    length: usize,
}

impl PackServer {
    pub fn start(packs: &Path) -> Result<Self> {
        let slug = "fra_for_eng";
        let course = course_from_directory_slug(slug).unwrap();
        let dir = packs.join(slug);
        let metadata = parse_hash_metadata(&fs::read_to_string(dir.join("language_data.hash"))?)?;
        let mut objects = HashMap::new();
        for part in PackPart::ALL {
            let meta = metadata.part(part);
            let path = dir.join(part.filename());
            if fs::metadata(&path)?.len() != meta.size as u64 {
                return Err(format!("Invalid fixture size for {}", part.slug()).into());
            }
            for index in 0..language_data_chunk_count(meta.size) {
                objects.insert(
                    format!("/{}", pack_chunk_key(course, part, meta, index)),
                    Object {
                        part: part.slug(),
                        path: path.clone(),
                        start: (index * LANGUAGE_DATA_CHUNK_SIZE) as u64,
                        length: language_data_chunk_len(meta.size, index),
                    },
                );
            }
        }
        let server = Server::http("127.0.0.1:0")?;
        let url = format!("http://{}", server.server_addr());
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let thread = thread::spawn(move || {
            let mut stats = Stats::default();
            while !stopping.load(Ordering::Relaxed) {
                if let Some(request) = server.recv_timeout(Duration::from_millis(100))? {
                    handle(request, &objects, &mut stats)?;
                }
            }
            Ok(stats)
        });
        Ok(Self {
            url,
            stop,
            thread: Some(thread),
        })
    }

    pub fn finish(mut self) -> Result<Stats> {
        self.stop.store(true, Ordering::Relaxed);
        self.thread
            .take()
            .unwrap()
            .join()
            .map_err(|_| "pack server panicked")?
    }
}

fn header(name: &str, value: impl ToString) -> Header {
    Header::from_bytes(name, value.to_string()).expect("valid HTTP header")
}

fn handle(request: Request, objects: &HashMap<String, Object>, stats: &mut Stats) -> Result<()> {
    if request.method() == &Method::Post {
        let code = if request.url() == "/__offline" {
            stats.offline = true;
            204
        } else {
            404
        };
        request.respond(Response::empty(code))?;
        return Ok(());
    }
    if request.method() != &Method::Get {
        request.respond(Response::empty(501))?;
        return Ok(());
    }
    let Some(object) = objects.get(request.url()) else {
        request.respond(Response::empty(404))?;
        return Ok(());
    };
    if stats.offline {
        stats.offline_downloads += 1;
        request.respond(Response::empty(503))?;
        return Ok(());
    }
    let mut file = File::open(&object.path)?;
    file.seek(SeekFrom::Start(object.start))?;
    let response = Response::new(
        200.into(),
        vec![header("Content-Type", "application/octet-stream")],
        file.take(object.length as u64),
        Some(object.length),
        None,
    )
    .with_chunked_threshold(usize::MAX);
    request.respond(response)?;
    stats.downloads.push((object.part, object.start));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpStream;

    #[test]
    fn serves_final_partial_chunk_as_standalone_object() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path().join("fra_for_eng");
        fs::create_dir(&dir)?;
        let size = LANGUAGE_DATA_CHUNK_SIZE + 3;
        fs::write(
            dir.join("language_data.hash"),
            format!("123;{size}\n456;1\n789;1"),
        )?;
        let mut core = File::create(dir.join(PackPart::Core.filename()))?;
        core.seek(SeekFrom::Start(LANGUAGE_DATA_CHUNK_SIZE as u64))?;
        core.write_all(b"end")?;
        fs::write(dir.join(PackPart::Sentences.filename()), b"s")?;
        fs::write(dir.join(PackPart::Illustrations.filename()), b"i")?;
        let server = PackServer::start(tmp.path())?;
        let mut stream = TcpStream::connect(server.url.strip_prefix("http://").unwrap())?;
        stream.write_all(
            b"GET /fra_for_eng/language_data_core_123.chunk_1_of_2.rkyv HTTP/1.0\r\n\r\n",
        )?;
        let mut response = String::new();
        stream.read_to_string(&mut response)?;
        assert!(response.lines().next().unwrap().contains(" 200 "));
        assert!(response.ends_with("\r\n\r\nend"));
        assert_eq!(
            server.finish()?.downloads,
            [("core", LANGUAGE_DATA_CHUNK_SIZE as u64)]
        );
        Ok(())
    }
}
