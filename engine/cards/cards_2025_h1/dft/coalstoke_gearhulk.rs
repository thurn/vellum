// Generated from the card store by `just card header`: notes go below the end marker.
//! Coalstoke Gearhulk {1}{B}{B}{R}{R}
//! Artifact Creature — Construct, 5/4
//!
//! Menace, deathtouch
//! When this creature enters, put target creature card with mana value 4 or less from a graveyard
//! onto the battlefield under your control with a finality counter on it. That creature gains
//! menace, deathtouch, and haste. At the beginning of your next end step, exile that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Objects, PutOnto};

pub static CARD: CardDef = Printed::CoalstokeGearhulk
    .keywords(Keywords::DEATHTOUCH.union(Keywords::MENACE))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                mana_value_at_most(4),
            ])))
            .effect(&sequence(&[
                put_onto_battlefield(&PutOnto {
                    objects: target(),
                    under: Some(Players::You),
                    tapped: false,
                    linked: false,
                    attacking: None,
                    attacking_if: None,
                    counters_if: None,
                    counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                    changed: &[],
                }),
                modify(
                    those(),
                    &[
                        Modification::AddKeywords(Keywords::MENACE),
                        Modification::AddKeywords(Keywords::DEATHTOUCH),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&exile(Objects::Carried)),
    ])
    .card();
