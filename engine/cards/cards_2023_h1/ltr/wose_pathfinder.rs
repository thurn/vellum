// Generated from the card store by `just card header`: notes go below the end marker.
//! Wose Pathfinder {1}{G}
//! Creature — Human Shaman, 1/1
//!
//! {T}: Add one mana of any color.
//! {6}{G}, {T}: Another target creature gets +3/+3 and gains trample until end of turn.
// End of the generated card header.
// Phase draft 9ff4b7311323: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WosePathfinder
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{6}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
