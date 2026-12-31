//! Regeneration that something follows ([`super::Effect::RegenerateThen`]).

use super::{Objects, Players};
use crate::AbilityIx;

/// "Regenerate [permanents]. When it regenerates this way, ..." or "You gain control of that
/// creature if it regenerates this way" ([`super::build::regenerate_then`]). What follows applies
/// only when the shield made here is the one used.
#[derive(Clone, Copy, Debug)]
pub struct RegenerateThen {
    pub objects: Objects,
    /// The ability of the face that says what follows.
    pub then: AbilityIx,
    /// The player whom the shield keeps, and whom that ability names as [`Players::ThatPlayer`]
    /// ([`super::build::regenerate_then_for`]).
    pub player: Option<Players>,
}
