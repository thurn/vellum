//! A choice among modes, including the ways to use a card.

mod piles;
mod unlock;
mod view;

/// The name of the row that holds a mode prompt's choices.
pub const WAYS: &str = "ways";

pub(crate) use view::ways_area;
pub(super) use view::{modal_faces, venture_card, way_faces, ways_with_centered_controls};

prompt_feature!(Mode, view::view, super::yes_no::own, view::details);
