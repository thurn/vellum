// Generated from the card store by `just card header`: notes go below the end marker.
//! Bane of Bala Ged {7}
//! Creature — Eldrazi, 7/5
//!
//! Whenever this creature attacks, defending player exiles two permanents they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaneOfBalaGed
    .abilities(&[whenever_attacks(&sequence(&[
        Effect::ChooseCards {
            player: defending_player(),
            among: permanents_controlled_by(&defending_player(), Filter::Any),
            count: Amount::Fixed(2),
            limit: PickLimit::Exactly,
            prompt: Prompt::new(Purpose::Choose).places(Place::Exile, Place::None),
        },
        exile(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
