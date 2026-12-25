// Generated from the card store by `just card header`: notes go below the end marker.
//! Night of the Sweets' Revenge {3}{G}
//! Enchantment
//!
//! When this enchantment enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice
//! this token: You gain 3 life.")
//! Foods you control have "{T}: Add {G}."
//! {5}{G}{G}, Sacrifice this enchantment: Creatures you control get +X/+X until end of turn, where
//! X is the number of Foods you control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::NightOfTheSweetsRevenge
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Food),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::of(mana("{5}{G}{G}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .where_x()
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Food),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Food),
                        Filter::Whose(&Players::You),
                    ]))),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card()
    .creating(&[&FOOD]);
