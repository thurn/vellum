// Generated from the card store by `just card header`: notes go below the end marker.
//! Origin of the Hidden Ones {3}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — This Saga deals 4 damage to any target.
//! II — Create two 1/1 black Assassin creature tokens with menace.
//! III — Whenever an Assassin you control attacks this turn, create a 1/1 black Assassin creature
//! token with menace that's tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ASSASSIN: CardDef = Token::AssassinToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::OriginOfTheHiddenOnes
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(4)),
        Ability::chapter(2).effect(&create_tokens(you(), &ASSASSIN, 2)),
        Ability::chapter(3).effect(&grant_trigger(3)),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Attacks,
                vellum_card::Subject::A(Filter::All(&[
                    Filter::Subtype(Subtype::Assassin),
                    yours(),
                ])),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&create_attacking_tokens(
            you(),
            &ASSASSIN,
            1,
            each_opponent(),
        )),
    ])
    .card()
    .creating(&[&ASSASSIN]);
