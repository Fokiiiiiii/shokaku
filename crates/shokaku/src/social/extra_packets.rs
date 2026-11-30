use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MAX_CLAIMS: usize = 10_000;
const MAX_REPORTS: usize = 4096;
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SocialExtraState {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub trophy_claims: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub equip_code_reports: BTreeMap<u32, u32>,
}

impl SocialExtraState {
    pub fn valid(&self) -> bool {
        self.trophy_claims.len() <= MAX_CLAIMS
            && self
                .trophy_claims
                .iter()
                .all(|(id, time)| *id != 0 && *time != 0)
            && self.equip_code_reports.len() <= MAX_REPORTS
            && self
                .equip_code_reports
                .iter()
                .all(|(id, time)| *id != 0 && *time != 0)
    }
}
