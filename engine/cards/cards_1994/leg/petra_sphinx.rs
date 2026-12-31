// Generated from the card store by `just card header`: notes go below the end marker.
//! Petra Sphinx {2}{W}{W}{W}
//! Creature — Sphinx, 3/4
//!
//! {T}: Target player chooses a card name, then reveals the top card of their library. If that card
//! has the chosen name, that player puts it into their hand. If it doesn't, the player puts it into
//! their graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PetraSphinx
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_value(target_player(), ChosenKind::CardName),
            reveal(top_of_library(&target_player(), 1)),
            if_else(
                Condition::HasChosenName(those()),
                &return_to_hand(those()),
                &put_into_graveyard(those()),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
