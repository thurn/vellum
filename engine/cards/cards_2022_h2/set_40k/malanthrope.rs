// Generated from the card store by `just card header`: notes go below the end marker.
//! Malanthrope {1}{G}{U}
//! Creature — Tyranid, 2/2
//!
//! Flying
//! Scavenge the Dead — When this creature enters, exile target player's graveyard. Put a +1/+1
//! counter on this creature for each creature card exiled this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Malanthrope
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            exile(graveyard_of(&target_player())),
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&Objects::Matching(
                    &Objects::Those,
                    Filter::Types(Types::CREATURE),
                )),
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(0, "Scavenge the Dead")])
    .card();
