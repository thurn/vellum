// Generated from the card store by `just card header`: notes go below the end marker.
//! Dazzling Theater {3}{W}
//! Enchantment — Room
//!
//! Creature spells you cast have convoke. (Your creatures can help cast those spells. Each creature
//! you tap while casting a creature spell pays for {1} or one mana of that creature's color.)
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Prop Room {2}{W}
//! Enchantment — Room
//!
//! Untap each creature you control during each other player's untap step.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::DazzlingTheaterPropRoom,
    &halves(
        Printed::DazzlingTheater.abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GrantPayment {
                spells: creature(),
                keyword: Keywords::CONVOKE,
            },
            when: When::AsUsual,
        })]),
        Printed::PropRoom.abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapDuringUntapStepOf {
                objects: permanents(Filter::All(&[creature(), yours()])),
                players: Players::EachOpponent,
            },
            when: When::AsUsual,
        })]),
    ),
));
