// Generated from the card store by `just card header`: notes go below the end marker.
//! Angrath, Minotaur Pirate {4}{B}{R}
//! Legendary Planeswalker — Angrath, loyalty 5
//!
//! +2: Angrath deals 1 damage to target opponent or planeswalker and each creature that player or
//! that planeswalker's controller controls.
//! −3: Return target Pirate card from your graveyard to the battlefield.
//! −11: Destroy all creatures target opponent controls. Angrath deals damage to that player equal
//! to their total power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use vellum_card::{KeywordEffect, SpecIx};

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngrathMinotaurPirate
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&Effect::DealDamage {
                to: target_and_their_creatures(SpecIx::new(0)),
                amount: Amount::Fixed(1),
            }),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Pirate),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::activated(Cost::loyalty(-11))
            .target(&TargetSpec::opponent())
            .effect(&Effect::Keyword(&KeywordEffect::DestroyThenDamageByPower {
                objects: permanents_controlled_by(
                    &Players::Target(SpecIx::new(0)),
                    Filter::Types(Types::CREATURE),
                ),
                player: Players::Target(SpecIx::new(0)),
            })),
    ])
    .card();
