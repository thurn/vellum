// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunflare Shaman {1}{R}
//! Creature — Elemental Shaman, 2/1
//!
//! {1}{R}, {T}: This creature deals X damage to any target and X damage to itself, where X is the
//! number of Elemental cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SunflareShaman
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .where_x()
            .target(&TargetSpec::any_target())
            .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[
                    (
                        Recipients::target(SpecIx::new(0)),
                        Amount::Count(&cards_in(
                            Zone::Graveyard,
                            &Players::You,
                            Filter::Subtype(Subtype::Elemental),
                        )),
                    ),
                    (
                        Recipients::Permanents(this()),
                        Amount::Count(&cards_in(
                            Zone::Graveyard,
                            &Players::You,
                            Filter::Subtype(Subtype::Elemental),
                        )),
                    ),
                ],
            })),
    ])
    .card();
