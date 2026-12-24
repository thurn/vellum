//! The the client client, its commands and its replay driver.

mod client;
pub mod command;
pub mod driver;
pub mod settings;
pub mod stories;

pub use app_screens::links::PeerLink;
pub use app_screens::performance::FrameRates;
pub use app_screens::screens::Screen;
pub use client::{
    BUG_HINT_IDLE_NS, BUG_HINT_NAME, BUG_HINT_SHOW_NS, Client, Config, Failure, FeatureInfo, Focus,
    Input, JoinFailure, JoinState, SaveFailure, composed_features, registered_features,
};
pub use kit_text::text::FontError;

#[doc(hidden)]
pub mod internal_tests {
    pub use crate::client::feature_tests;
    pub use crate::driver::check_tests;
}
