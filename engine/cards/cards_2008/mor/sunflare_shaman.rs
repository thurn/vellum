// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunflare Shaman {1}{R}
//! Creature — Elemental Shaman, 2/1
//!
//! {1}{R}, {T}: This creature deals X damage to any target and X damage to itself, where X is the
//! number of Elemental cards in your graveyard.
// End of the generated card header.
// Provisional (unread cb322e2e341d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SunflareShaman
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .where_x()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Subtype(Subtype::Elemental),
                    )),
                },
                Effect::DealDamage {
                    to: Recipients::Permanents(this()),
                    amount: Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Subtype(Subtype::Elemental),
                    )),
                },
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
