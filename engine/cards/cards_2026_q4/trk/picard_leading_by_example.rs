// Generated from the card store by `just card header`: notes go below the end marker.
//! Picard, Leading by Example {1}{W}
//! Legendary Creature — Human Officer, 2/2
//!
//! {1}, {T}: Another target creature gets +X/+X until end of turn, where X is Picard's power.
//! Activate only as a sorcery.
// End of the generated card header.
// Phase draft bd949f975e84: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PicardLeadingByExample
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .where_x()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Power(Objects::This),
                    &Amount::Power(Objects::This),
                )],
                Duration::EndOfTurn,
            ))],
    )
    .card();
