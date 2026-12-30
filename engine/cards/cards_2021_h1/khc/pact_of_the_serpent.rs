// Generated from the card store by `just card header`: notes go below the end marker.
//! Pact of the Serpent {1}{B}{B}
//! Sorcery
//!
//! Choose a creature type. Target player draws X cards and loses X life, where X is the number of
//! creatures they control of the chosen type.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of creatures they control of the chosen type."
const THEIR_CHOSEN: Amount = Amount::Count(&permanents_controlled_by(
    &const { target_player() },
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Chosen(ChosenKind::CreatureType),
    ]),
));

pub static CARD: CardDef = Printed::PactOfTheSerpent
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::CreatureType),
            Effect::Draw {
                player: target_player(),
                count: THEIR_CHOSEN,
            },
            Effect::LoseLife {
                player: target_player(),
                amount: THEIR_CHOSEN,
            },
        ]))])
    .card();
