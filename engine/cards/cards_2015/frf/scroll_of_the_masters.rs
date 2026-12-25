// Generated from the card store by `just card header`: notes go below the end marker.
//! Scroll of the Masters {2}
//! Artifact
//!
//! Whenever you cast a noncreature spell, put a lore counter on this artifact.
//! {3}, {T}: Target creature you control gets +1/+1 until end of turn for each lore counter on this
//! artifact.
// End of the generated card header.
// Provisional (unread 1c61408744d7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrollOfTheMasters
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::Lore,
            1,
        )),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Counters(Objects::This, CounterKind::Lore),
                    &Amount::Counters(Objects::This, CounterKind::Lore),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
