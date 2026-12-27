// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Strength {1}{B}
//! Sorcery
//!
//! Choose target creature. Mill three cards, then put a +1/+1 counter on that creature for each
//! creature card in your graveyard. (To mill three cards, put the top three cards of your library
//! into your graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraveStrength
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            mill(you(), 3),
            Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
