// Generated from the card store by `just card header`: notes go below the end marker.
//! Space Beleren {2}{W}{U}
//! Legendary Planeswalker — Jace, loyalty 3
//!
//! Space sculptor (Space Beleren divides the battlefield into alpha, beta, and gamma sectors. If a
//! creature isn't assigned to a sector, its controller assigns it to one. Opponents assign first.)
//! +1: Creatures in each sector can be blocked this turn only by creatures in the same sector.
//! −1: Put a +1/+1 counter on each creature in the sector of your choice.
//! −5: Destroy all creatures in the sector of your choice.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpaceBeleren
    .keywords(Keywords::SPACE_SCULPTOR)
    .abilities(&[
        Ability::loyalty(1).effect(&change_rule(
            &RuleChange {
                players: Players::EachPlayer,
                what: Governed::BlockSameSector,
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::loyalty(-1).effect(&sequence(&[
            CHOOSE_SECTOR,
            add_counters(those(), CounterKind::PlusOne, 1),
        ])),
        Ability::loyalty(-5).effect(&sequence(&[CHOOSE_SECTOR, destroy(those())])),
    ])
    .card();
