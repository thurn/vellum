// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Candelabra {G}
//! Creature — Human Wizard, 1/2
//!
//! {X}, {T}: Untap X target lands.
// End of the generated card header.
// Provisional (unread 381eb823096f, rulings, ui): `just set debt` says what is left to settle.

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
