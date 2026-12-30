// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderdrum Soloist {1}{R}
//! Creature — Dwarf Bard, 1/3
//!
//! Reach
//! Opus — Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each
//! opponent. If five or more mana was spent to cast that spell, this creature deals 3 damage to
//! each opponent instead.
// End of the generated card header.
// Provisional (unread bbdf07ce2645, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderdrumSoloist
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&if_else(
            Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ),
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(3),
            },
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Opus")])
    .card();
