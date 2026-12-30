// Generated from the card store by `just card header`: notes go below the end marker.
//! Latulla, Keldon Overseer {3}{R}{R}
//! Legendary Creature — Human Spellshaper, 3/3
//!
//! {X}{R}, {T}, Discard two cards: Latulla deals X damage to any target.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::LatullaKeldonOverseer
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}{R}"),
        &[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Discard,
                Chosen {
                    zone: Zone::Hand,
                    filter: Filter::Any,
                    other: false,
                    measure: Measure::Count(2),
                },
            ),
        ],
    ))
    .target(&TargetSpec::any_target())
    .effect(&Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::X,
    })])
    .card();
