// Generated from the card store by `just card header`: notes go below the end marker.
//! Kingpin, Wilson Fisk {3}{B}
//! Legendary Creature — Human Villain, 3/6
//!
//! Menace
//! Whenever you sacrifice Kingpin or another creature, create two Treasure tokens. This ability
//! triggers only once each turn. (They're artifacts with "{T}, Sacrifice this token: Add one mana
//! of any color.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::KingpinWilsonFisk
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::sacrifices(
                Players::You,
                vellum_card::Subject::ThisOr(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .triggers_once_each_turn()
    .effect(&create_tokens(you(), &TREASURE, 2))])
    .card()
    .creating(&[&TREASURE]);
