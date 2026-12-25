// Generated from the card store by `just card header`: notes go below the end marker.
//! The Spear of Leonidas {2}{R}
//! Legendary Artifact — Equipment
//!
//! Whenever equipped creature attacks, choose one —
//! • Bull Rush — It gains double strike until end of turn.
//! • Summon — Create Phobos, a legendary 3/2 red Horse creature token.
//! • Revelation — Discard two cards, then draw two cards.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PHOBOS: CardDef = Token::Phobos.card();

const EQUIPPED_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::TheSpearOfLeonidas
    .abilities(&[
        Ability::triggered(&EQUIPPED_ATTACKS).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    Objects::TriggeredOn,
                    &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                    Duration::EndOfTurn,
                ),
                &[],
            )
            .costed(ManaCost::NONE, Some("Bull Rush")),
            Mode::new(&create_tokens(you(), &PHOBOS, 1), &[])
                .costed(ManaCost::NONE, Some("Summon")),
            Mode::new(&sequence(&[discard(you(), 2), draw(you(), 2)]), &[])
                .costed(ManaCost::NONE, Some("Revelation")),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&PHOBOS]);
