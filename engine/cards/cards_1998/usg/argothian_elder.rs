// Generated from the card store by `just card header`: notes go below the end marker.
//! Argothian Elder {3}{G}
//! Creature — Elf Druid, 2/2
//!
//! {T}: Untap two target lands.
// End of the generated card header.
// Phase draft 2d44927c4347: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgothianElder
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
