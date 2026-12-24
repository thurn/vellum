// Generated from the card store by `just card header`: notes go below the end marker.
//! Tamiyo Meets the Story Circle {1}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Until your next turn, whenever a creature attacks you or a planeswalker you control, it gets
//! -2/-0 until end of turn.
//! II — Discard any number of cards, then investigate twice for each card discarded this way.
//! III — Shuffle up to three target cards from your graveyard into your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;
use vellum_card::{KeywordEffect, Subject};

pub static CARD: CardDef = Printed::TamiyoMeetsTheStoryCircle
    .abilities(&[
        Ability::chapter(1).effect(&grant_trigger(3)),
        Ability::chapter(2).effect(&sequence(&[
            discard_up_to(you(), u8::MAX),
            Effect::Keyword(&KeywordEffect::InvestigateTimes {
                player: you(),
                times: &Amount::Times(2, &Amount::ThatMany),
                token: &CLUE,
            }),
        ])),
        Ability::chapter(3)
            .target(&TargetSpec::up_to(3, TargetKind::GraveyardCard, yours()))
            .effect(&shuffle_into(you(), target())),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Attacks,
                Subject::AttackingYouOrYourPlaneswalkers,
            )
            .until(Duration::UntilYourNextTurn),
        )
        .effect(&modify(
            that_card(),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&CLUE]);
