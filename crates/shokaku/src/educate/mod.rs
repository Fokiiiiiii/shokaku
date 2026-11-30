pub mod child_preferences;
pub mod child_shop;
pub mod child_state;
pub mod collection_shop;
pub mod ending_collection;
pub mod home_events;
pub mod lifecycle;
pub mod new_choices;
pub mod new_final;
pub mod new_flow;
pub mod new_lifecycle;
pub mod new_map_and_interactions;
mod new_rules;
pub mod plan_submission;
pub mod plans_and_site_progress;
pub mod random_site_options;
pub mod routes;
pub mod target_progress;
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
