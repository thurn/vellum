//! Screen arrangements and dimensions supplied by a layout profile.

use serde::Deserialize;

use crate::data::tuning::positive;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ScreenMetrics {
    #[serde(deserialize_with = "positive")]
    pub action_height: f32,
    #[serde(deserialize_with = "positive")]
    pub action_gap: f32,
    #[serde(deserialize_with = "positive")]
    pub action_text: f32,
    #[serde(deserialize_with = "positive")]
    pub list_row: f32,
    pub bug: BugScreen,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BugScreen {
    #[serde(deserialize_with = "positive")]
    pub hint: f32,
    #[serde(deserialize_with = "positive")]
    pub padding_y: f32,
    #[serde(deserialize_with = "positive")]
    pub padding_x: f32,
    #[serde(deserialize_with = "positive")]
    pub radius: f32,
    #[serde(deserialize_with = "positive")]
    pub gap: f32,
    #[serde(deserialize_with = "positive")]
    pub title: f32,
    #[serde(deserialize_with = "positive")]
    pub description_least: f32,
    #[serde(deserialize_with = "positive")]
    pub description_most: f32,
    #[serde(deserialize_with = "positive")]
    pub submit_width: f32,
}
