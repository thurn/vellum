// Generated from the card store by `just card header`: notes go below the end marker.
//! Shard of the Void Dragon {4}{B}{B}{B}
//! Creature — C'tan, 7/7
//!
//! Flying
//! Spear of the Void Dragon — Whenever this creature attacks, each opponent sacrifices a nonland
//! permanent of their choice.
//! Matter Absorption — Whenever an artifact is put into a graveyard from the battlefield or is put
//! into exile from the battlefield, put two +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (unread ed990053fa8b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShardOfTheVoidDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&sacrifice_chosen(
            each_opponent(),
            Filter::Not(&Filter::Types(Types::LAND)),
            1,
        )),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::DiesOrExiled,
                    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Spear of the Void Dragon"),
        FlavorWord::new(1, "Matter Absorption"),
    ])
    .card();
