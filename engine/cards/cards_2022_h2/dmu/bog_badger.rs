// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog Badger {2}{G}
//! Creature — Badger, 3/3
//!
//! Kicker {B} (You may pay an additional {B} as you cast this spell.)
//! When this creature enters, if it was kicked, creatures you control gain menace until end of
//! turn. (A creature with menace can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread 9b8326a94e40, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogBadger
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
