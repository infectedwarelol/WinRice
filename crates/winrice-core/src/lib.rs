pub mod backup;
pub mod change;
pub mod color;
pub mod error;
pub mod palette;
pub mod render;

pub use backup::{ApplyReport, RestorePlan, RevertAction, StateLayout};
pub use change::{Change, ConfigKey, PendingChange, plan_changes};
pub use color::Color;
pub use error::CoreError;
pub use palette::{Fonts, Location, Mode, ModeColors, Palette};
pub use render::{ColorView, TemplateRenderer, color_views};
