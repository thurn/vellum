// Generated from the card store by `just card header`: notes go below the end marker.
//! Hinterland Hermit {1}{R}
//! Creature — Human Werewolf, 2/1
//!
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Hinterland Scourge
//! Creature — Werewolf, 3/2
//!
//! This creature must be blocked if able.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HinterlandHermit,
    PrintedShape::HinterlandHermit,
    &[
        Printed::HinterlandHermit.abilities(&[werewolf_front()]),
        Printed::HinterlandScourge.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::MustBeBlocked(Objects::This),
                when: When::AsUsual,
            }),
            werewolf_back(),
        ]),
    ],
);
