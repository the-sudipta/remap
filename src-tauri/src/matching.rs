use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::profile::{MatchingMode, MatchingOptions};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SourceRecord {
    pub row: u32,
    pub key: String,
    pub name: String,
    pub mark: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DestinationRecord {
    pub row: u32,
    pub key: String,
    pub name: String,
    pub existing_value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateKey {
    pub key: String,
    pub rows: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LinkedRow {
    pub destination_row: u32,
    pub source_row: u32,
    pub key: String,
    pub name: String,
    pub mark: f64,
    pub existing_value: String,
    pub overwrites_existing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PossibleLink {
    pub destination_row: u32,
    pub source_row: u32,
    pub destination_key: String,
    pub destination_name: String,
    pub source_key: String,
    pub source_name: String,
    pub score: f64,
    pub mark: f64,
    pub existing_value: String,
    pub overwrites_existing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NonLink {
    pub destination_row: u32,
    pub key: String,
    pub name: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MatchOutcome {
    pub linked: Vec<LinkedRow>,
    pub possible_links: Vec<PossibleLink>,
    pub non_links: Vec<NonLink>,
    pub duplicate_source_keys: Vec<DuplicateKey>,
    pub duplicate_destination_keys: Vec<DuplicateKey>,
    pub blank_source_key_rows: Vec<u32>,
    pub blank_destination_key_rows: Vec<u32>,
}

pub fn normalize_key(raw: &str) -> String {
    let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some((whole, fraction)) = collapsed.split_once('.') {
        if !whole.is_empty()
            && whole.chars().all(|character| character.is_ascii_digit())
            && !fraction.is_empty()
            && fraction.chars().all(|character| character == '0')
        {
            return whole.to_owned();
        }
    }
    collapsed.to_uppercase()
}

fn duplicates<T>(records: &[T], key: impl Fn(&T) -> (&str, u32)) -> Vec<DuplicateKey> {
    let mut seen: HashMap<String, Vec<u32>> = HashMap::new();
    for record in records {
        let (raw_key, row) = key(record);
        let normalized = normalize_key(raw_key);
        if !normalized.is_empty() {
            seen.entry(normalized).or_default().push(row);
        }
    }
    let mut duplicates: Vec<_> = seen
        .into_iter()
        .filter(|(_, rows)| rows.len() > 1)
        .map(|(key, mut rows)| {
            rows.sort_unstable();
            DuplicateKey { key, rows }
        })
        .collect();
    duplicates.sort_by(|a, b| a.key.cmp(&b.key));
    duplicates
}

pub fn match_records(
    source: &[SourceRecord],
    destination: &[DestinationRecord],
    options: &MatchingOptions,
) -> MatchOutcome {
    let duplicate_source_keys = duplicates(source, |record| (&record.key, record.row));
    let duplicate_destination_keys = duplicates(destination, |record| (&record.key, record.row));
    let blank_source_key_rows = source
        .iter()
        .filter(|record| normalize_key(&record.key).is_empty())
        .map(|record| record.row)
        .collect();
    let blank_destination_key_rows = destination
        .iter()
        .filter(|record| normalize_key(&record.key).is_empty())
        .map(|record| record.row)
        .collect();

    if !duplicate_source_keys.is_empty() || !duplicate_destination_keys.is_empty() {
        return MatchOutcome {
            duplicate_source_keys,
            duplicate_destination_keys,
            blank_source_key_rows,
            blank_destination_key_rows,
            ..MatchOutcome::default()
        };
    }

    let source_index: HashMap<String, &SourceRecord> = source
        .iter()
        .filter_map(|record| {
            let key = normalize_key(&record.key);
            (!key.is_empty()).then_some((key, record))
        })
        .collect();
    let fuzzy_enabled = matches!(options.mode, MatchingMode::ExactThenFuzzy);
    let threshold = options.fuzzy_threshold.clamp(0.0, 1.0);
    let mut outcome = MatchOutcome {
        duplicate_source_keys,
        duplicate_destination_keys,
        blank_source_key_rows,
        blank_destination_key_rows,
        ..MatchOutcome::default()
    };

    let mut unmatched_for_fuzzy = Vec::new();
    let mut claimed_source_rows = HashSet::new();

    // First complete all exact decisions so a later fuzzy suggestion can never reuse
    // a Source row already linked to an exact Destination identity.
    for destination_record in destination {
        let destination_key = normalize_key(&destination_record.key);
        if destination_key.is_empty() {
            outcome.non_links.push(NonLink {
                destination_row: destination_record.row,
                key: destination_record.key.clone(),
                name: destination_record.name.clone(),
                reason: "The Destination matching cell is blank.".into(),
            });
            continue;
        }
        if let Some(source_record) = source_index.get(&destination_key) {
            if let Some(mark) = source_record.mark {
                claimed_source_rows.insert(source_record.row);
                outcome.linked.push(LinkedRow {
                    destination_row: destination_record.row,
                    source_row: source_record.row,
                    key: destination_record.key.clone(),
                    name: if destination_record.name.is_empty() {
                        source_record.name.clone()
                    } else {
                        destination_record.name.clone()
                    },
                    mark,
                    existing_value: destination_record.existing_value.clone(),
                    overwrites_existing: !destination_record.existing_value.trim().is_empty(),
                });
            } else {
                outcome.non_links.push(NonLink {
                    destination_row: destination_record.row,
                    key: destination_record.key.clone(),
                    name: destination_record.name.clone(),
                    reason: "The matching Source row has no numeric mark to transfer.".into(),
                });
            }
            continue;
        }
        unmatched_for_fuzzy.push(destination_record);
    }

    for destination_record in unmatched_for_fuzzy {
        let destination_key = normalize_key(&destination_record.key);
        if fuzzy_enabled {
            let best = source
                .iter()
                .filter_map(|record| {
                    let source_key = normalize_key(&record.key);
                    if source_key.is_empty()
                        || record.mark.is_none()
                        || claimed_source_rows.contains(&record.row)
                    {
                        return None;
                    }
                    Some((record, strsim::jaro_winkler(&destination_key, &source_key)))
                })
                .filter(|(_, score)| *score >= threshold)
                .max_by(|left, right| left.1.total_cmp(&right.1));
            if let Some((source_record, score)) = best {
                claimed_source_rows.insert(source_record.row);
                outcome.possible_links.push(PossibleLink {
                    destination_row: destination_record.row,
                    source_row: source_record.row,
                    destination_key: destination_record.key.clone(),
                    destination_name: destination_record.name.clone(),
                    source_key: source_record.key.clone(),
                    source_name: source_record.name.clone(),
                    score,
                    mark: source_record.mark.expect("filtered numeric mark"),
                    existing_value: destination_record.existing_value.clone(),
                    overwrites_existing: !destination_record.existing_value.trim().is_empty(),
                });
                continue;
            }
        }

        outcome.non_links.push(NonLink {
            destination_row: destination_record.row,
            key: destination_record.key.clone(),
            name: destination_record.name.clone(),
            reason: "No matching Source key was found.".into(),
        });
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exact_options() -> MatchingOptions {
        MatchingOptions {
            mode: MatchingMode::Exact,
            fuzzy_threshold: 0.92,
        }
    }

    #[test]
    fn normalizes_whitespace_case_and_whole_numbers() {
        assert_eq!(normalize_key("  ab   12  "), "AB 12");
        assert_eq!(normalize_key("421.0"), "421");
        assert_eq!(normalize_key("00421"), "00421");
        assert_eq!(normalize_key("00421.0"), "00421");
        assert_eq!(normalize_key("23-10000-1"), "23-10000-1");
    }

    #[test]
    fn exact_match_uses_key_not_row_order() {
        let source = vec![SourceRecord {
            row: 8,
            key: "24-10000-1".into(),
            name: "Student".into(),
            mark: Some(82.0),
        }];
        let destination = vec![DestinationRecord {
            row: 3,
            key: "24-10000-1".into(),
            name: "Student".into(),
            existing_value: String::new(),
        }];
        let outcome = match_records(&source, &destination, &exact_options());
        assert_eq!(outcome.linked.len(), 1);
        assert_eq!(outcome.linked[0].source_row, 8);
        assert_eq!(outcome.linked[0].destination_row, 3);
    }

    #[test]
    fn duplicate_keys_block_matching() {
        let source = vec![
            SourceRecord {
                row: 2,
                key: "A".into(),
                name: String::new(),
                mark: Some(10.0),
            },
            SourceRecord {
                row: 9,
                key: "a".into(),
                name: String::new(),
                mark: Some(20.0),
            },
        ];
        let outcome = match_records(&source, &[], &exact_options());
        assert_eq!(outcome.duplicate_source_keys[0].rows, vec![2, 9]);
        assert!(outcome.linked.is_empty());
    }

    #[test]
    fn possible_link_never_becomes_automatic_link() {
        let source = vec![SourceRecord {
            row: 2,
            key: "MOHAMMAD RAHMAN".into(),
            name: "Mohammad Rahman".into(),
            mark: Some(70.0),
        }];
        let destination = vec![DestinationRecord {
            row: 2,
            key: "MD RAHMAN".into(),
            name: "Md Rahman".into(),
            existing_value: String::new(),
        }];
        let outcome = match_records(
            &source,
            &destination,
            &MatchingOptions {
                mode: MatchingMode::ExactThenFuzzy,
                fuzzy_threshold: 0.75,
            },
        );
        assert!(outcome.linked.is_empty());
        assert_eq!(outcome.possible_links.len(), 1);
    }

    #[test]
    fn fuzzy_score_equal_to_threshold_is_included_as_possible_only() {
        let source_key = "MOHAMMAD RAHMAN";
        let destination_key = "MD RAHMAN";
        let threshold = strsim::jaro_winkler(destination_key, source_key);
        let source = vec![SourceRecord {
            row: 2,
            key: source_key.into(),
            name: String::new(),
            mark: Some(70.0),
        }];
        let destination = vec![DestinationRecord {
            row: 3,
            key: destination_key.into(),
            name: String::new(),
            existing_value: String::new(),
        }];
        let outcome = match_records(
            &source,
            &destination,
            &MatchingOptions {
                mode: MatchingMode::ExactThenFuzzy,
                fuzzy_threshold: threshold,
            },
        );
        assert!(outcome.linked.is_empty());
        assert_eq!(outcome.possible_links.len(), 1);
    }

    #[test]
    fn one_source_row_is_never_reused_by_fuzzy_suggestions() {
        let source = vec![SourceRecord {
            row: 2,
            key: "MOHAMMAD RAHMAN".into(),
            name: String::new(),
            mark: Some(70.0),
        }];
        let destination = vec![
            DestinationRecord {
                row: 3,
                key: "MD RAHMAN".into(),
                name: String::new(),
                existing_value: String::new(),
            },
            DestinationRecord {
                row: 4,
                key: "MOHAMED RAHMAN".into(),
                name: String::new(),
                existing_value: String::new(),
            },
        ];
        let outcome = match_records(
            &source,
            &destination,
            &MatchingOptions {
                mode: MatchingMode::ExactThenFuzzy,
                fuzzy_threshold: 0.70,
            },
        );
        assert_eq!(outcome.possible_links.len(), 1);
        assert_eq!(outcome.non_links.len(), 1);
    }
}
