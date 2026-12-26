//! A flip of the source onto the battlefield.

use super::Effect;
use crate::Filter;

/// The controller chooses a player's mat and throws the source onto it.
#[derive(Clone, Copy, Debug)]
pub struct Throw {
    /// Which permanents have a place on the mat, apart from the source itself.
    pub onto: Filter,
    /// After a complete turn, run these instructions once. The first instruction
    /// sees the touched permanents as [`crate::Objects::Those`].
    pub hit: &'static [Effect],
}
