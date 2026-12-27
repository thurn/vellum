// Generated from the card store by `just card header`: notes go below the end marker.
//! Stensia Banquet {2}{R}
//! Sorcery
//!
//! Stensia Banquet deals damage to target opponent or planeswalker equal to the number of Vampires
//! you control.
//! Draw a card.
// End of the generated card header.
// Provisional (unread afe581851850, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::StensiaBanquet
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                ]))),
            },
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
