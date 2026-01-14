mod resource_tick;
mod replication;
mod combat;
pub mod wave;

pub use resource_tick::resource_tick;
pub use replication::{replication, ReplicationOrder, ReplicationQueue};
pub use wave::{HiveCore, WavePlugin, WaveState};
