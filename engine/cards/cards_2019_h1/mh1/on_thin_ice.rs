// Generated from the card store by `just card header`: notes go below the end marker.
//! On Thin Ice {W}
//! Snow Enchantment — Aura
//!
//! Enchant snow land you control
//! When this Aura enters, exile target creature an opponent controls until this Aura leaves the
//! battlefield.
// End of the generated card header.
// Phase draft 9ab84cb6edb5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OnThinIce
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
            Filter::Supertypes(Supertypes::SNOW),
        ]))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
    ])
    .card();
