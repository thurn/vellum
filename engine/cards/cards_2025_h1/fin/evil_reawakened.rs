// Generated from the card store by `just card header`: notes go below the end marker.
//! Evil Reawakened {4}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield with two additional +1/+1
//! counters on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvilReawakened
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[(CounterKind::PlusOne, Amount::Fixed(2))],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();
