// Generated from the card store by `just card header`: notes go below the end marker.
//! Tymaret, Chosen from Death {B}{B}
//! Legendary Enchantment Creature — Demigod, 2/*
//!
//! Tymaret's toughness is equal to your devotion to black. (Each {B} in the mana costs of
//! permanents you control counts toward your devotion to black.)
//! {1}{B}: Exile up to two target cards from graveyards. You gain 1 life for each creature card
//! exiled this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TymaretChosenFromDeath
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[toughness_is(&Amount::Devotion {
                players: Players::You,
                colors: Colors::BLACK,
            })],
        }),
        Ability::activated(Cost::mana(mana("{1}{B}")))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&sequence(&[
                exile(target()),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Count(&Objects::Matching(
                        &Objects::Those,
                        Filter::Types(Types::CREATURE),
                    )),
                },
            ])),
    ])
    .card();
