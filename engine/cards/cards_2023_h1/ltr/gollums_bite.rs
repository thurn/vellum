// Generated from the card store by `just card header`: notes go below the end marker.
//! Gollum's Bite {B}
//! Instant
//!
//! Target creature gets -2/-2 until end of turn.
//! {3}{B}, Exile this card from your graveyard: The Ring tempts you. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread d4db4f21c10f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GollumsBite
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(
            mana("{3}{B}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .effect(&ring_tempts(you())),
    ])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
