pub mod actions;
pub mod lifecycle;
pub mod new_choices;
pub mod new_final;
pub mod new_flow;
pub mod new_lifecycle;
pub mod new_packets;
mod new_rules;
pub mod packets;
pub mod queries;
pub mod routes;
pub(crate) mod task_rewards;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EndingCollection {
    pub completed: std::collections::BTreeSet<u32>,
    pub unlocked: std::collections::BTreeSet<u32>,
}

pub(crate) fn preserve_legacy_endings(
    document: &mut crate::player::document::PlayerDocument,
    legacy: Vec<u32>,
) {
    if !legacy.is_empty() {
        document
            .educate_endings
            .get_or_insert_with(Default::default)
            .unlocked
            .extend(legacy);
    }
}
