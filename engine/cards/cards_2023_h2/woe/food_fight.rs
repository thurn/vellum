// Generated from the card store by `just card header`: notes go below the end marker.
//! Food Fight {1}{R}
//! Enchantment
//!
//! Artifacts you control have "{2}, Sacrifice this artifact: It deals damage to any target equal to
//! 1 plus the number of permanents named Food Fight you control."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::FoodFight
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })
    .recipient_first()])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Plus(
                    1,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Whose(&Players::You),
                        Filter::Named("Food Fight"),
                    ]))),
                ),
            }),
    ])
    .card();
