//! Display-only morphology.
use crate::features::{Mood, Morphology, Number, Person, Polite, Tense, VerbForm};

pub fn morphology_label(readings: &[Morphology]) -> String {
    morphology_label_with(readings, str::to_owned)
}

/// Hosts localize display labels without changing course content or card identity.
pub fn morphology_label_with(readings: &[Morphology], label: impl Fn(&str) -> String) -> String {
    let mut rows: Vec<[String; 4]> = Morphology::ordinary_readings(readings)
        .into_iter()
        .map(|m| match m.verb_form {
            // Hindi declines its infinitives, but the name says enough.
            Some(VerbForm::Infinitive) => Morphology {
                verb_form: m.verb_form,
                ..Default::default()
            },
            _ => m,
        })
        .map(|m| {
            let mut agreement = Vec::new();
            if let Some(person) = m.person {
                agreement.push(label(match person {
                    Person::Zeroth => "0th-person",
                    Person::First => "1st-person",
                    Person::Second => "2nd-person",
                    Person::Third => "3rd-person",
                    Person::Fourth => "4th-person",
                }));
            }
            if let Some(number) = m.number {
                agreement.push(label(match number {
                    Number::Singular => "singular",
                    Number::Plural => "plural",
                    Number::Dual => "dual",
                    Number::Trial => "trial",
                    Number::Paucal => "paucal",
                    Number::GreaterPaucal => "greater paucal",
                    Number::GreaterPlural => "greater plural",
                    Number::Inverse => "inverse number",
                    Number::Count => "count plural",
                    Number::PluraleTantum => "plural-only",
                    Number::Collective => "collective",
                }));
            }
            if let Some(gender) = m.gender {
                agreement.push(label(&format!("{gender:?}").to_lowercase()));
            }
            if let Some(polite) = m.politeness {
                agreement.push(label(match polite {
                    Polite::Intimate => "intimate",
                    Polite::Informal => "informal",
                    Polite::Formal => "formal",
                    Polite::Elev => "elevated",
                    Polite::Humb => "humble",
                }));
            }
            let form = match (m.verb_form, m.tense) {
                // Commands have no tense of their own, but Hindi has future ones.
                (_, tense) if m.mood == Some(Mood::Imperative) => {
                    (tense == Some(Tense::Future)).then_some("future tense")
                }
                (Some(VerbForm::Infinitive), _) => Some("infinitive"),
                (Some(VerbForm::Gerund), _) => Some("gerund"),
                (Some(VerbForm::Participle), Some(Tense::Past)) => Some("past participle"),
                (Some(VerbForm::Participle), Some(Tense::Present)) => Some("present participle"),
                (Some(VerbForm::Participle), _) => Some("participle"),
                (None, Some(Tense::Past)) => Some("past tense"),
                (None, Some(Tense::Present)) => Some("present tense"),
                (None, Some(Tense::Future)) => Some("future tense"),
                (None, Some(Tense::Imperfect)) => Some("imperfect tense"),
                (None, Some(Tense::Pluperfect)) => Some("pluperfect tense"),
                (None, None) => None,
            };
            let form = form.map(&label).unwrap_or_default();
            let mood = match m.mood {
                // The indicative is the default, so naming it adds nothing.
                None | Some(Mood::Indicative) => String::new(),
                Some(mood) => label(&format!("{mood:?}").to_lowercase()),
            };
            let case = m
                .case
                .map(|case| label(&format!("{case:?}").to_lowercase()))
                .unwrap_or_default();
            [agreement.join(&label(" ")), form, mood, case]
        })
        .filter(|row| row.iter().any(|s| !s.is_empty()))
        .collect();
    // Keep data order. There is no frequency signal with which to rank readings.
    let mut unique = Vec::new();
    rows.retain(|row| {
        if unique.contains(row) {
            false
        } else {
            unique.push(row.clone());
            true
        }
    });
    let Some(first) = rows.first() else {
        return String::new();
    };
    let shared: Vec<_> = (0..4)
        .filter(|&column| rows.iter().all(|row| row[column] == first[column]))
        .collect();
    let mut parts = Vec::new();
    let alternatives = rows
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .filter(|(column, text)| !shared.contains(column) && !text.is_empty())
                .map(|(_, text)| text.as_str())
                .collect::<Vec<_>>()
                .join(&label(", "))
        })
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(&label(" / "));
    if !alternatives.is_empty() {
        parts.push(alternatives);
    }
    parts.extend(
        shared
            .into_iter()
            .filter(|&column| !first[column].is_empty())
            .map(|column| first[column].clone()),
    );
    parts.join(&label(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hindi_alternatives_keep_agreement_together() {
        let readings = [
            Morphology {
                person: Some(Person::Second),
                number: Some(Number::Singular),
                politeness: Some(Polite::Intimate),
                tense: Some(Tense::Present),
                ..Default::default()
            },
            Morphology {
                person: Some(Person::Third),
                number: Some(Number::Singular),
                tense: Some(Tense::Present),
                ..Default::default()
            },
        ];
        assert_eq!(
            morphology_label(&readings),
            "2nd-person singular intimate / 3rd-person singular, present tense"
        );
        let plural = [
            Morphology {
                person: Some(Person::First),
                number: Some(Number::Plural),
                tense: Some(Tense::Present),
                ..Default::default()
            },
            Morphology {
                person: Some(Person::Third),
                number: Some(Number::Plural),
                tense: Some(Tense::Present),
                ..Default::default()
            },
            Morphology {
                person: Some(Person::Second),
                politeness: Some(Polite::Formal),
                tense: Some(Tense::Present),
                ..Default::default()
            },
        ];
        assert_eq!(
            morphology_label(&plural),
            "1st-person plural / 3rd-person plural / 2nd-person formal, present tense"
        );
        assert_eq!(morphology_label(&[]), "");
    }

    #[test]
    fn names_moods_and_non_finite_forms() {
        let finite = |person, tense, mood| Morphology {
            person: Some(person),
            number: Some(Number::Singular),
            tense,
            mood: Some(mood),
            ..Default::default()
        };
        let non_finite = |verb_form, tense| Morphology {
            verb_form: Some(verb_form),
            tense,
            ..Default::default()
        };
        let falar = [
            non_finite(VerbForm::Infinitive, None),
            finite(Person::First, Some(Tense::Future), Mood::Subjunctive),
        ];
        assert_eq!(morphology_label(&falar), "infinitive");
        let fosse = [finite(
            Person::Third,
            Some(Tense::Imperfect),
            Mood::Subjunctive,
        )];
        assert_eq!(
            morphology_label(&fosse),
            "3rd-person singular, imperfect tense, subjunctive"
        );
        let karo = [
            finite(Person::Second, Some(Tense::Future), Mood::Subjunctive),
            finite(Person::Second, Some(Tense::Present), Mood::Imperative),
        ];
        assert_eq!(morphology_label(&karo), "2nd-person singular, imperative");
        let come = [
            non_finite(VerbForm::Infinitive, None),
            non_finite(VerbForm::Participle, Some(Tense::Past)),
        ];
        assert_eq!(morphology_label(&come), "infinitive / past participle");
    }
}
