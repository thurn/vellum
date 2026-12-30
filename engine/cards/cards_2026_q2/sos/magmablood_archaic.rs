// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmablood Archaic {2/R}{2/R}{2/R}
//! Creature — Avatar, 2/2
//!
//! Reach, trample
//! Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.
//! Whenever you cast an instant or sorcery spell, creatures you control get +1/+0 until end of turn
//! for each color of mana spent to cast that spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmabloodArchaic
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::ColorsSpent),
        )),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&modify(
            permanents(creature_you_control()),
            &[Modification::plus_pt_by(
                &Amount::Paid(PaidAmount::ColorsSpentOf(Objects::TriggeredOn)),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Spell))]),
    ])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
