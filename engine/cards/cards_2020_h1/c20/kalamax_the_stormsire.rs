// Generated from the card store by `just card header`: notes go below the end marker.
//! Kalamax, the Stormsire {1}{G}{U}{R}
//! Legendary Creature — Elemental Dinosaur, 4/4
//!
//! Whenever you cast your first instant spell each turn, if Kalamax is tapped, copy that spell. You
//! may choose new targets for the copy.
//! Whenever you copy an instant spell, put a +1/+1 counter on Kalamax.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KalamaxTheStormsire
    .abilities(&[
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Types(Types::INSTANT))
                .numbered(CastNumber::ByCasterMatching(1)),
        )
        .only_if(&Condition::Is(this(), Filter::Tapped))
        .effect(&copy_spell(Objects::TriggeredOn)),
        Ability::triggered(&Trigger::copies(
            Players::You,
            Filter::Types(Types::INSTANT),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::That(ReferenceNoun::Spell))])])
    .card();
