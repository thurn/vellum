// Generated from the card store by `just card header`: notes go below the end marker.
//! Opaline Bracers {4}
//! Artifact — Equipment
//!
//! Sunburst (This artifact enters with a charge counter on it for each color of mana spent to cast
//! it.)
//! Equipped creature gets +X/+X, where X is the number of charge counters on this Equipment.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread d477c1d4a1d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpalineBracers
    .abilities(&[
        Ability::sunburst(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Charge),
                &Amount::Counters(Objects::This, CounterKind::Charge),
                PtSigns::Plus,
            )],
        })
        .where_x(),
        Ability::equip(mana("{2}")),
    ])
    .card();
