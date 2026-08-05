use serde::{Deserialize, Serialize};

use crate::{
    excel_engine::ResolvedMapping,
    matching::{DuplicateKey, LinkedRow, NonLink, PossibleLink},
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TransferDetails {
    pub linked: Vec<LinkedRow>,
    pub possible_links: Vec<PossibleLink>,
    pub non_links: Vec<NonLink>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TransferReport {
    pub run_at: String,
    pub profile_id: String,
    pub profile_name: String,
    pub source_path: String,
    pub destination_path: String,
    pub backup_path: Option<String>,
    pub source_mapping: ResolvedMapping,
    pub destination_mapping: ResolvedMapping,
    pub linked_count: usize,
    pub possible_link_count: usize,
    pub non_link_count: usize,
    pub overwrite_count: usize,
    pub written_count: usize,
    pub is_blocked: bool,
    pub duplicate_source_keys: Vec<DuplicateKey>,
    pub duplicate_destination_keys: Vec<DuplicateKey>,
    pub blank_source_key_rows: Vec<u32>,
    pub blank_destination_key_rows: Vec<u32>,
    pub warnings: Vec<String>,
    pub details: TransferDetails,
}
