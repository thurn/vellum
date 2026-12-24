// Generated from the card store by `just card header`: notes go below the end marker.
//! Stiltzkin, Moogle Merchant {W}
//! Legendary Creature — Moogle, 1/2
//!
//! Lifelink
//! {2}, {T}: Target opponent gains control of another target permanent you control. If they do, you
//! draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StiltzkinMoogleMerchant
    .keywords(Keywords::LIFELINK)
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .targeting(&[
                TargetSpec::opponent(),
                TargetSpec::permanent(yours()).other(),
            ])
            .effect(&sequence(&[
                modify(
                    nth_target(1),
                    &[Modification::ControlBy(&target_player())],
                    Duration::Indefinite,
                ),
                if_then(Condition::Did, &draw(you(), 1)),
            ]))],
    )
    .card();
