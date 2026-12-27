// Generated from the card store by `just card header`: notes go below the end marker.
//! Lammastide Weave {1}{G}
//! Instant
//!
//! Choose a card name, then target player mills a card. If a card with the chosen name was milled
//! this way, you gain life equal to its mana value.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LammastideWeave
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::CardName),
            mill(target_player(), 1),
            if_then(
                Condition::HasChosenName(Objects::Those),
                &Effect::GainLife {
                    player: Players::You,
                    amount: Amount::ManaValue(those()),
                },
            ),
            draw(you(), 1),
        ]))])
    .card();
