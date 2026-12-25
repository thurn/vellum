// Generated from the card store by `just card header`: notes go below the end marker.
//! Lacerate Flesh {4}{R}
//! Sorcery
//!
//! Lacerate Flesh deals 4 damage to target creature. Create a number of Blood tokens equal to the
//! amount of excess damage dealt to that creature this way. (They're artifacts with "{1}, {T},
//! Discard a card, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 0548d16e377b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::LacerateFlesh
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            create_tokens_arriving(you(), &BLOOD, Amount::ExcessDamage(target()), Arrival::NONE),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card()
    .creating(&[&BLOOD]);
