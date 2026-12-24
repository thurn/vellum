// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Coalflinger {1}{R}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! First strike
//! {R}, {T}: Attacking creatures gain first strike until end of turn.
// End of the generated card header.
// Provisional (unread e02010109035, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkkiCoalflinger
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
