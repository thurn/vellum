// Generated from the card store by `just card header`: notes go below the end marker.
//! Argothian Elder {3}{G}
//! Creature — Elf Druid, 2/2
//!
//! {T}: Untap two target lands.
// End of the generated card header.
// Provisional (unread 2d44927c4347, rulings, ui): `just set debt` says what is left to settle.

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
