// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Feast {1}{B}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, this enchantment deals 1 damage to you.
//! Whenever a creature is put into an opponent's graveyard from the battlefield, you gain life
//! equal to its toughness.
// End of the generated card header.
// Provisional (unread 8bcda72f2283, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimFeast
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 1)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard {
                        from: Some(Zone::Battlefield),
                    },
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .whose(Players::EachOpponent)
            },
        )
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(Objects::TriggeredOn),
        }),
    ])
    .card();
