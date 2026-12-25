// Generated from the card store by `just card header`: notes go below the end marker.
//! Eldrazi Displacer {2}{W}
//! Creature — Eldrazi, 3/3
//!
//! Devoid (This card has no color.)
//! {2}{C}: Exile another target creature, then return it to the battlefield tapped under its
//! owner's control. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (unread d9883fb85405, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::EldraziDisplacer
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{C}")))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield(those())
            }),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
