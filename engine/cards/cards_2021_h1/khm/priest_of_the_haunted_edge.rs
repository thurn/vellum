// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of the Haunted Edge {1}{B}
//! Snow Creature — Zombie Cleric, 0/4
//!
//! {T}, Sacrifice this creature: Target creature gets -X/-X until end of turn, where X is the
//! number of snow lands you control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 5fda44330b04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriestOfTheHauntedEdge
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .as_a_sorcery()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::SNOW),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::SNOW),
                ]))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
