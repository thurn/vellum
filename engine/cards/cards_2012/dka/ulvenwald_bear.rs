// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulvenwald Bear {2}{G}
//! Creature — Bear, 2/2
//!
//! Morbid — When this creature enters, if a creature died this turn, put two +1/+1 counters on
//! target creature.
// End of the generated card header.
// Provisional (unread c0d4d5266361, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UlvenwaldBear
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 2))])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();
