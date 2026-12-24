// Generated from the card store by `just card header`: notes go below the end marker.
//! Immersturm Predator {2}{B}{R}
//! Creature — Vampire Dragon, 3/3
//!
//! Flying
//! Whenever this creature becomes tapped, exile up to one target card from a graveyard and put a
//! +1/+1 counter on this creature.
//! Sacrifice another creature: This creature gains indestructible until end of turn. Tap it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImmersturmPredator
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&sequence(&[
                exile(target()),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ])),
    ])
    .card();
