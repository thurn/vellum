// Generated from the card store by `just card header`: notes go below the end marker.
//! Magebane Lizard {1}{R}
//! Creature — Lizard, 1/4
//!
//! Whenever a player casts a noncreature spell, this creature deals damage to that player equal to
//! the number of noncreature spells they've cast this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The spells the trigger names and counts.
const NONCREATURE: Filter = noncreature();

pub static CARD: CardDef = Printed::MagebaneLizard
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, NONCREATURE)).effect(
            &Effect::DealDamage {
                to: Recipients::Players(Players::ThatPlayer),
                amount: Amount::Tally(
                    Players::ThatPlayer,
                    Tally::SpellsCastMatching(&NONCREATURE),
                    Span::ThisTurn,
                ),
            },
        ),
    ])
    .card();
