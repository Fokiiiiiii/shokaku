pub mod auto;
pub mod auto_run;
pub mod auto_time;
pub mod battle_packets;
pub mod battle_quit;
pub mod campaign;
mod cooperative;
pub mod drop_ship_history;
pub mod elite;
pub mod escort_info;
pub mod remaster_award;
pub mod remaster_progress;
pub mod remaster_tickets;
pub mod routes;
pub mod rows;

#[cfg(test)]
pub(crate) use drop_ship_history as queries;
pub mod daily_rows;
