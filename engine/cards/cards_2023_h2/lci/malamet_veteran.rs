// Generated from the card store by `just card header`: notes go below the end marker.
//! Malamet Veteran {4}{G}
//! Creature — Cat Warrior, 5/4
//!
//! Trample
//! Descend 4 — Whenever this creature attacks, if there are four or more permanent cards in your
//! graveyard, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 39a8f5527f72, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalametVeteran
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::PERMANENT),
            )),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .flavor_words(&[FlavorWord::new(0, "Descend 4")])
    .card();
