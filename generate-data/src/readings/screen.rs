//! After a menu is repaired, find the settled uses that may belong to its new entries.
//!
//! A repair only adds meanings and readings, so a settled use can change only by moving to an
//! addition. Asking the full question again for every use is expensive and mostly pointless: in one
//! Chinese build 93% of 328,530 answers came back the same and 3% moved to an addition. Instead,
//! uses whose full question is already answered take that answer, and the rest are shown to the
//! model together, many per request, to pick the ones worth asking again.
use super::*;
use std::collections::HashMap;

/// More uses per request is cheaper but misses more of the ones that moved.
const USES: usize = 40;

const SYSTEM: &str = "A learner's dictionary lists the meanings and readings of a word, and every use of the word in our sentences is already filed under one of them. New entries have just been added for the word, because some use didn't fit the old list. Please find the uses that belong under a new entry.

You get the old list (\"listed\"), the new entries (\"added\"), and numbered uses. Each use has its sentence, with the word marked «like this», and the number of the listed meaning it is filed under now.

For each use, work out what the marked word means in its whole sentence, then compare the listed meaning it has now with the added entries. Return in fits_added the numbers of the uses where an added entry describes the word better than its present one, including uses where the two are close and you would want to look again. Leave out uses whose present meaning is at least as good. Often only a few belong, and sometimes none or nearly all.

The marked text can cut across a word boundary, and sentences can be short or without context; go by the most natural understanding.";

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Answer {
    fits_added: Vec<usize>,
}

/// What a repair added to one word's menu, beside what was there.
#[derive(Clone, Serialize)]
struct Menu {
    listed: Vec<serde_json::Value>,
    added: Vec<serde_json::Value>,
}

impl Menu {
    /// Identifies one judgement on its own, so that a use keeps it whichever uses share its request.
    fn verdict_key(&self, u: &Use) -> String {
        let key = serde_json::json!([self, u.marked, u.meaning]).to_string();
        format!("{:032x}", xxhash_rust::xxh3::xxh3_128(key.as_bytes()))
    }
}

fn menu(before: &[SenseReadings], after: &[SenseReadings]) -> Menu {
    let mut menu = Menu {
        listed: vec![],
        added: vec![],
    };
    for sense in after {
        // A word's single unsplit sense is 0 until a repair gives it company.
        let old = before.iter().find(|s| s.index.max(1) == sense.index.max(1));
        let (listed, added): (Vec<_>, Vec<_>) = sense
            .readings
            .iter()
            .partition(|r| old.is_some_and(|s| s.readings.contains(r)));
        if old.is_some() {
            menu.listed.push(serde_json::json!({"meaning":sense.index.max(1),"gloss":sense.gloss,"readings":listed}));
        }
        if !added.is_empty() {
            let mut entry = serde_json::json!({"gloss":sense.gloss,"readings":added});
            if old.is_some() {
                entry["note"] = "a listed meaning with another reading".into();
            }
            menu.added.push(entry);
        }
    }
    menu
}

/// One settled use of a word whose menu changed.
struct Use {
    marked: String,
    meaning: u32,
    key: (String, usize),
}

struct Request {
    menu: Menu,
    uses: Vec<Use>,
}
impl Request {
    fn prompt(&self, language: Language) -> String {
        let uses: Vec<_> = self
            .uses
            .iter()
            .enumerate()
            .map(|(i, u)| serde_json::json!({"use":i + 1,"meaning":u.meaning,"sentence":u.marked}))
            .collect();
        serde_json::json!({"language":language.frozen_prompt_name(),"listed":self.menu.listed,"added":self.menu.added,"uses":uses})
            .to_string()
    }
}

/// Saved judgements: does the use need asking again?
struct Verdicts {
    path: String,
    known: HashMap<String, bool>,
}
impl Verdicts {
    fn load(language: Language) -> Result<Self> {
        let path = format!(".cache/readings/{}-screened.jsonl", language.code());
        let known = match std::fs::read_to_string(&path) {
            Ok(rows) => rows
                .lines()
                .map(serde_json::from_str)
                .collect::<Result<_, _>>()?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => HashMap::new(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self { path, known })
    }

    fn add(&mut self, new: Vec<(String, bool)>) -> Result<()> {
        let mut file = std::io::BufWriter::new(
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)?,
        );
        for row in &new {
            writeln!(file, "{}", serde_json::to_string(row)?)?;
        }
        file.flush()?;
        self.known.extend(new);
        Ok(())
    }
}

/// The settled uses, by sentence and position, to put through the full question again.
/// `changed` has the repaired words' menus from before.
pub(super) async fn reconsider(
    data: &CorpusReadings,
    language: Language,
    groups: &Groups,
    changed: &BTreeMap<Gram<String>, Vec<SenseReadings>>,
) -> Result<BTreeSet<(String, usize)>> {
    let mut verdicts = Verdicts::load(language)?;
    let mut again = BTreeSet::new();
    let (mut known, mut unjudged) = (0, Vec::new());
    for (gram, before) in changed {
        let menu = menu(before, &data.hierarchies[gram]);
        if menu.added.is_empty() {
            continue;
        }
        for o in &groups[gram] {
            let key = (o.text.clone(), o.gram_index);
            let Some(choice) = data.labels.get(&key).and_then(|l| l.first()) else {
                continue;
            };
            let u = Use {
                marked: o.marked(),
                meaning: choice.sense.max(1),
                key,
            };
            let verdict = verdicts.known.get(&menu.verdict_key(&u));
            known += usize::from(verdict.is_some());
            match verdict {
                Some(true) => _ = again.insert(u.key),
                Some(false) => {}
                None => unjudged.push((gram, o, u)),
            }
        }
    }
    let lookups: Vec<_> = unjudged.iter().map(|(gram, o, _)| (*gram, *o)).collect();
    let answered = occurrence::already_answered(data, language, &lookups).await?;
    let mut to_screen: BTreeMap<&Gram<String>, Vec<Use>> = BTreeMap::new();
    let mut saved = 0;
    for ((gram, _, u), answered) in unjudged.into_iter().zip(answered) {
        if answered {
            saved += 1;
            again.insert(u.key);
        } else {
            to_screen.entry(gram).or_default().push(u);
        }
    }
    let mut requests = Vec::new();
    for (gram, mut uses) in to_screen {
        let menu = menu(&changed[gram], &data.hierarchies[gram]);
        while !uses.is_empty() {
            let rest = uses.split_off(uses.len().min(USES));
            requests.push(Request {
                menu: menu.clone(),
                uses: std::mem::replace(&mut uses, rest),
            });
        }
    }
    println!(
        "readings[{}]: menu repair changed {} words; settled uses already answered={saved}, already screened={known}, to screen={} in {} requests",
        language.code(),
        changed.len(),
        requests.iter().map(|r| r.uses.len()).sum::<usize>(),
        requests.len()
    );
    let client = crate::apply_cache_only(
        crate::base_chat_client("gpt-6-luna").with_reasoning_effort("medium"),
    );
    let mut new = Vec::new();
    let mut unanswered = 0;
    for (request, answer) in
        batch::<_, Answer>(&client, SYSTEM, &requests, |r| r.prompt(language)).await?
    {
        // Without a usable answer the present labels stand, and the next build asks again.
        let Ok(answer) = answer else {
            unanswered += request.uses.len();
            continue;
        };
        for (i, u) in request.uses.iter().enumerate() {
            let moved = answer.fits_added.contains(&(i + 1));
            if moved {
                again.insert(u.key.clone());
            }
            new.push((request.menu.verdict_key(u), moved));
        }
    }
    println!(
        "readings[{}]: screened {} uses, {} to ask again, {unanswered} without an answer",
        language.code(),
        new.len(),
        new.iter().filter(|(_, moved)| *moved).count()
    );
    verdicts.add(new)?;
    Ok(again)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sense(index: u32, gloss: &str, readings: &[&str]) -> SenseReadings {
        SenseReadings {
            index,
            kind: "meaning".into(),
            gloss: gloss.into(),
            readings: readings.iter().map(|r| r.to_string()).collect(),
            synthetic_readings: BTreeSet::new(),
        }
    }

    #[test]
    fn a_menu_separates_what_the_repair_added() {
        let before = [sense(0, "", &["le"])];
        let after = [
            sense(1, "done", &["le", "la"]),
            sense(2, "finish", &["liǎo"]),
        ];
        let menu = menu(&before, &after);
        assert_eq!(
            menu.listed,
            [serde_json::json!({"meaning":1,"gloss":"done","readings":["le"]})]
        );
        assert_eq!(menu.added.len(), 2);
        assert_eq!(menu.added[0]["readings"], serde_json::json!(["la"]));
        assert_eq!(menu.added[1]["gloss"], "finish");
    }
}
