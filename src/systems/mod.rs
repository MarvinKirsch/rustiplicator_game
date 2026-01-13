mod resource_tick;
mod replication;
mod combat;

pub use resource_tick::resource_tick;
pub use replication::{replication, ReplicationQueue};
// pub use combat::*;  // Uncomment when combat system is used
