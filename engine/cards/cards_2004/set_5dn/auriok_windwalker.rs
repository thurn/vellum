// Generated from the card store by `just card header`: notes go below the end marker.
//! Auriok Windwalker {3}{W}
//! Creature — Human Wizard, 2/3
//!
//! Flying
//! {T}: Attach target Equipment you control to target creature you control.
// End of the generated card header.
// Phase draft f961356286cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuriokWindwalker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()])),
            TargetSpec::permanent(creature_you_control()),
        ])
        .effect(&attach(target(), nth_target(1)))])
    .card();
