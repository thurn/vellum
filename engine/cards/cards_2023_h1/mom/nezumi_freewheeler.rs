// Generated from the card store by `just card header`: notes go below the end marker.
//! Nezumi Freewheeler {3}{B}
//! Creature — Rat Samurai, 3/3
//!
//! Menace
//! When this creature enters, each player mills three cards. (To mill three cards, a player puts
//! the top three cards of their library into their graveyard.)
//! {5}{W/P}: Transform this creature. Activate only as a sorcery. ({W/P} can be paid with either
//! {W} or 2 life.)
//!
//! Hideous Fleshwheeler
//! Creature — Phyrexian Rat, 4/5
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature transforms into Hideous Fleshwheeler, put target permanent card with mana
//! value 2 or less from a graveyard onto the battlefield under your control.
// End of the generated card header.
// Provisional (unread 2673d9e4b907, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = card_with_shape(
    Card::NezumiFreewheeler,
    PrintedShape::NezumiFreewheeler,
    &[
        Printed::NezumiFreewheeler
            .keywords(Keywords::MENACE)
            .abilities(&[
                when_enters(&mill(each_player(), 3)),
                Ability::activated(Cost::mana(mana("{W/P}{5}")))
                    .as_a_sorcery()
                    .effect(&transform(this())),
            ]),
        Printed::HideousFleshwheeler
            .keywords(Keywords::MENACE)
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Transforms,
                vellum_card::Subject::This,
            ))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::PERMANENT), mana_value_at_most(2)]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }))]),
    ],
);
