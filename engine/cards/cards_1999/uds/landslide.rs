// Generated from the card store by `just card header`: notes go below the end marker.
//! Landslide {R}
//! Sorcery
//!
//! Sacrifice any number of Mountains. Landslide deals that much damage to target player or
//! planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Landslide
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            sequence(&[
                choose_any_number(
                    you(),
                    cards_in(
                        Zone::Battlefield,
                        &you(),
                        Filter::Subtype(Subtype::Mountain),
                    ),
                    Prompt::new(Purpose::Sacrifice),
                ),
                sacrifice(those()),
            ]),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ThatMany,
            },
        ]))])
    .card();
