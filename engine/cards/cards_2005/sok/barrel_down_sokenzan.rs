// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrel Down Sokenzan {2}{R}
//! Instant — Arcane
//!
//! Sweep — Return any number of Mountains you control to their owner's hand. Barrel Down Sokenzan
//! deals damage to target creature equal to twice the number of Mountains returned this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::BarrelDownSokenzan
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            sequence(&[
                Effect::ChooseCards {
                    player: you(),
                    among: cards_in(
                        Zone::Battlefield,
                        &you(),
                        Filter::Subtype(Subtype::Mountain),
                    ),
                    count: Amount::Fixed(u8::MAX),
                    limit: PickLimit::UpTo,
                    prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
                },
                return_to_hand(those()),
            ]),
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Times(2, &Amount::ThatMany),
            },
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Sweep")])
    .card();
