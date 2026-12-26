// Generated from the card store by `just card header`: notes go below the end marker.
//! Alchemist's Gift {B}
//! Instant
//!
//! Target creature gets +1/+1 and gains your choice of deathtouch or lifelink until end of turn.
//! (Any amount of damage a creature with deathtouch deals to a creature is enough to destroy it.
//! Damage dealt by a creature with lifelink also causes its controller to gain that much life.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlchemistsGift
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            modify_by_choice(
                target(),
                &[
                    Modification::AddKeywords(Keywords::DEATHTOUCH),
                    Modification::AddKeywords(Keywords::LIFELINK),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
