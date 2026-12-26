// Generated from the card store by `just card header`: notes go below the end marker.
//! God-Eternal Kefnet {2}{U}{U}
//! Legendary Creature — Zombie God, 4/5
//!
//! Flying
//! You may reveal the first card you draw each turn as you draw it. Whenever you reveal an instant
//! or sorcery card this way, copy that card and you may cast the copy. That copy costs {2} less to
//! cast.
//! When God-Eternal Kefnet dies or is put into exile from the battlefield, you may put it into its
//! owner's library third from the top.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;

const REVEALED: Trigger = Trigger::of(
    TriggerEvent::RevealFirstDraw,
    Subject::A(instant_or_sorcery()),
);

const AFTER_LEAVING: Objects = Objects::And(
    &Objects::TriggeredOnIn(Zone::Graveyard),
    &Objects::TriggeredOnIn(Zone::Exile),
);

pub static CARD: CardDef = Printed::GodEternalKefnet
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&REVEALED).effect(&Effect::MayCast {
            player: you(),
            card: Objects::TriggeredOn,
            terms: &CastTerms::PLAIN.costing_less(2),
            free_below: None,
            copy: true,
            face: CastFace::Up,
            within_x: false,
            any_number: false,
            instead: None,
        }),
        Ability::triggered(&Trigger::of(TriggerEvent::DiesOrExiled, Subject::This)).effect(&may(
            you(),
            &put_into_library(AFTER_LEAVING, LibraryPosition::FromTop(3)),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
