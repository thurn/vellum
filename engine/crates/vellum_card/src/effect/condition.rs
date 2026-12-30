//! Conditions: whether an instruction is carried out, or an ability triggers.

pub mod casting_docs;
pub mod combat_docs;
mod comparison;
mod nested;
mod paid;
mod player_damage;
mod question;
mod resolution;
mod settled;
mod shorthand;
mod turn_point;

pub use comparison::Comparison;
pub use player_damage::PlayerDamage;
pub use question::Condition;
pub use turn_point::{TurnPoint, during};

impl Condition {
    /// The most times that [`Condition::CycledThisNameAtLeast`] can ask for.
    pub const CYCLES_COUNTED: u8 = 15;
}
