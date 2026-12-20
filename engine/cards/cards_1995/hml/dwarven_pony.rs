// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Pony {R}
//! Creature — Horse, 1/1
//!
//! {1}{R}, {T}: Target Dwarf creature gains mountainwalk until end of turn. (It can't be blocked as
//! long as defending player controls a Mountain.)
// End of the generated card header.
// Phase draft 6fa6e412c174: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenPony
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Dwarf),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::MOUNTAINWALK)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
