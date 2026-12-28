//! Repack only the drawings of already-built courses, after editing them:
//! `cargo run --release --bin illustrations -- fra_for_eng spa_for_eng`
use anyhow::Context;
use language_utils::language_pack::{course_from_directory_slug, load_split_dir, write_split_dir};

fn main() -> anyhow::Result<()> {
    for slug in std::env::args().skip(1) {
        println!("{slug}");
        let course = course_from_directory_slug(&slug).context("not a course directory")?;
        let dir = std::path::Path::new("out").join(slug);
        let pack = load_split_dir(&dir)?;
        let illustrations = generate_data::illustrations::build(course, &pack)?;
        write_split_dir(&dir, pack, &illustrations)?;
    }
    Ok(())
}
