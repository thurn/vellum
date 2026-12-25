// Generated from the card store by `just card header`: notes go below the end marker.
//! Junji, the Midnight Sky {3}{B}{B}
//! Legendary Creature — Dragon Spirit, 5/5
//!
//! Flying, menace
//! When Junji dies, choose one —
//! • Each opponent discards two cards and loses 2 life.
//! • Put target non-Dragon creature card from a graveyard onto the battlefield under your control.
//! You lose 2 life.
// End of the generated card header.
// Provisional (unread 0d952fcfe0c8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::JunjiTheMidnightSky
    .keywords(Keywords::FLYING.union(Keywords::MENACE))
    .abilities(&[
        Ability::triggered(&Trigger::DIES).choosing(&Modal::choose_one(&[
            Mode::new(
                &sequence(&[discard(each_opponent(), 2), lose_life(each_opponent(), 2)]),
                &[],
            ),
            Mode::new(
                &sequence(&[
                    put_onto_battlefield(&PutOnto {
                        objects: target(),
                        under: Some(you()),
                        tapped: false,
                        linked: false,
                        attacking: None,
                        counters: &[],
                        changed: &[],
                        attacking_if: None,
                        counters_if: None,
                    }),
                    lose_life(you(), 2),
                ]),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Subtype(Subtype::Dragon)),
                    ]),
                )],
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::Stop])])
    .card();
