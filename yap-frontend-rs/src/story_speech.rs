//! Which words of a story's line are said aloud. The manuscripts follow each
//! language's typography: quotation marks, or a dash before the speech.
#![expect(
    clippy::string_slice,
    reason = "every offset is where a match in the same string starts or ends"
)]
use language_utils::Language;
use std::ops::Range;

/// French sets nothing between the speech and its tag, so the tag is known by
/// its verb: `— Oui, dit son père. On va rester.`
const FRENCH_TAG_VERBS: &[&str] = &[
    "dit",
    "dis",
    "dites",
    "disent",
    "demande",
    "demandent",
    "répond",
    "réponds",
    "crie",
    "crient",
    "murmure",
    "explique",
    "ajoute",
    "fait",
    "continue",
    "chuchote",
    "hurle",
    "reprend",
    "souffle",
    "lance",
    "répète",
    "appelle",
    "propose",
    "pense",
    "écrit",
    "annonce",
    "lit",
    "chante",
];

/// Where the first tag in `text` is, up to the stop that ends it.
fn french_tag(text: &str) -> Option<Range<usize>> {
    let stop = |c: char| matches!(c, '.' | ',' | '!' | '?' | '…');
    text.match_indices(char::is_whitespace)
        .map(|(at, space)| (at, at + space.len()))
        .find(|&(at, start)| {
            let tag = &text[start..];
            let words = [
                "me ", "te ", "lui ", "leur ", "nous ", "vous ", "se ", "m'", "s'",
            ]
            .iter()
            .find_map(|pronoun| tag.strip_prefix(pronoun))
            .unwrap_or(tag);
            let verb = words.split([' ', '-']).next().unwrap();
            text[..at].ends_with(stop)
                && verb.len() < words.len()
                && FRENCH_TAG_VERBS.contains(&verb)
        })
        .map(|(_, start)| {
            let end = text[start..].find(stop).map_or(text.len(), |at| start + at);
            start..text.len() - text[end..].trim_start_matches(stop).len()
        })
}

/// The spoken parts of a line somebody says something in, without the marks
/// around them. Everything else is narration, or a mark.
pub fn spoken(line: &str, language: Language) -> Vec<Range<usize>> {
    if !line.starts_with(['—', '–']) {
        return quoted(line);
    }
    if language == Language::French {
        let mut start = 0;
        let mut spoken = vec![];
        while let Some(tag) = french_tag(&line[start..]) {
            spoken.push(start..start + tag.start);
            start += tag.end;
        }
        spoken.push(start..line.len());
        return spoken;
    }
    // Each dash changes between speech and narration, except that Russian also
    // writes one for "is", even after a title: `«Чайка» — это…`.
    let mut spoken = vec![];
    let mut start = Some(0);
    for (at, dash) in line.match_indices(['—', '–']).skip(1) {
        match start {
            Some(from) => {
                let ends_phrase = line[..at]
                    .trim_end()
                    .ends_with(|c: char| !c.is_alphanumeric() && c != '»');
                if language != Language::Russian || ends_phrase {
                    spoken.push(from..at);
                    start = None;
                }
            }
            // `—Gracias —dijo Iván—. Pero…`: the stop belongs to the tag.
            None => {
                let after = at + dash.len();
                let rest = line[after..].trim_start_matches(['.', ',', ':', ';', '!', '?', '…']);
                start = Some(line.len() - rest.len());
            }
        }
    }
    spoken.extend(start.map(|from| from..line.len()));
    spoken
}

fn quoted(line: &str) -> Vec<Range<usize>> {
    let mut spoken = vec![];
    // The marks now open, what closes them, how deep, and where the words start.
    let mut open: Option<(char, char, usize, usize)> = None;
    for (at, c) in line.char_indices() {
        match &mut open {
            Some((_, close, depth, start)) if c == *close => {
                *depth -= 1;
                if *depth == 0 {
                    spoken.push(*start..at);
                    open = None;
                }
            }
            Some((mark, _, depth, _)) if c == *mark => *depth += 1,
            Some(_) => {}
            None => {
                let close = match c {
                    // Speech that began before this line.
                    '”' => {
                        spoken.push(0..at);
                        continue;
                    }
                    '„' => '“',
                    '“' => '”',
                    '«' => '»',
                    '「' => '」',
                    '『' => '』',
                    _ => continue,
                };
                open = Some((c, close, 1, at + c.len_utf8()));
            }
        }
    }
    spoken.extend(open.map(|(_, _, _, start)| start..line.len()));
    spoken
}

/// The marks [`spoken`] leaves out, which a bubble says better.
pub fn is_mark(c: char) -> bool {
    matches!(
        c,
        '—' | '–' | '„' | '“' | '”' | '«' | '»' | '「' | '」' | '『' | '』'
    )
}

#[cfg(test)]
#[test]
fn speech_is_told_from_its_tags() {
    let said = |line: &str, language| {
        spoken(line, language)
            .into_iter()
            .map(|range| {
                line[range]
                    .trim_matches(|c| c == ' ' || is_mark(c))
                    .to_owned()
            })
            .collect::<Vec<_>>()
    };
    let french = Language::French;
    assert_eq!(
        said("— Oui, dit son père. On va rester.", french),
        ["Oui,", "On va rester."]
    );
    assert_eq!(said("— On te dit tout.", french), ["On te dit tout."]);
    assert_eq!(
        said(
            "—Gracias —dijo Iván—. Pero hay algo más.",
            Language::SpanishLatinAmerican
        ),
        ["Gracias", "Pero hay algo más."]
    );
    assert_eq!(
        said("— Это — дом! — говорит Тимур.", Language::Russian),
        ["Это — дом!"]
    );
    assert_eq!(
        said("— Но «Чайка» — это пьеса.", Language::Russian),
        ["Но «Чайка» — это пьеса."]
    );
    assert_eq!(
        said("Er lacht. „Nein“, sagt er. „Sag „ja“!“", Language::German),
        ["Nein", "Sag „ja“!"]
    );
    assert_eq!(
        said("好吧。”老魏说，“我没去过。”", Language::ChineseSimplified),
        ["好吧。", "我没去过。"]
    );
    assert_eq!(
        said("「本当に？」と圭介さん。", Language::Japanese),
        ["本当に？"]
    );
}
