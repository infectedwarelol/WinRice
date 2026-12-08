pub mod backup;
pub mod change;
pub mod error;
pub mod palette;
pub mod render;

pub use backup::{ApplyReport, RestorePlan, RevertAction, StateLayout};
pub use change::{Change, ConfigKey, PendingChange, plan_changes};
pub use error::CoreError;
pub use palette::{Color, Palette};
pub use render::TemplateRenderer;
