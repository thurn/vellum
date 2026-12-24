// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Candelabra {G}
//! Creature — Human Wizard, 1/2
//!
//! {X}, {T}: Untap X target lands.
// End of the generated card header.
// Phase draft 381eb823096f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheCandelabra
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Untap(target()))],
    )
    .card();
