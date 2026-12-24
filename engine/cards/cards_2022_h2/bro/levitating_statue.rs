// Generated from the card store by `just card header`: notes go below the end marker.
//! Levitating Statue {2}
//! Artifact
//!
//! Flying
//! Whenever you cast a noncreature spell, put a +1/+1 counter on this artifact.
//! {2}: This artifact becomes a 1/1 Construct artifact creature until end of turn.
// End of the generated card header.
// Provisional (unread ad78c3d55688, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LevitatingStatue
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Construct),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
