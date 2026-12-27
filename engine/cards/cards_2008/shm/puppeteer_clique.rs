// Generated from the card store by `just card header`: notes go below the end marker.
//! Puppeteer Clique {3}{B}{B}
//! Creature — Faerie Wizard, 3/2
//!
//! Flying
//! When this creature enters, put target creature card from an opponent's graveyard onto the
//! battlefield under your control. It gains haste. At the beginning of your next end step, exile
//! it.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Objects, PutOnto};

pub static CARD: CardDef = Printed::PuppeteerClique
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Owned(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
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
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(2, those()),
            ])),
        Ability::persist(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&exile(Objects::Carried)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
