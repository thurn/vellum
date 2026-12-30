// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectacular Skywhale {2}{U}{R}
//! Creature — Elemental Whale, 1/4
//!
//! Flying
//! Opus — Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of
//! turn. If five or more mana was spent to cast that spell, put three +1/+1 counters on this
//! creature instead.
// End of the generated card header.
// Provisional (unread 74ef6204402b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectacularSkywhale
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&if_else(
            Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ),
            &add_counters(this(), CounterKind::PlusOne, 3),
            &modify(this(), &[Modification::ModifyPt(3, 0)], Duration::EndOfTurn),
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Opus")])
    .card();
