// Generated from the card store by `just card header`: notes go below the end marker.
//! The Bloodsky Massacre {1}{B}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a 2/3 red Demon Berserker creature token with menace.
//! II — Whenever a Berserker attacks this turn, you draw a card and you lose 1 life.
//! III — Add {R} for each Berserker you control. Until end of turn, you don't lose this mana as
//! steps and phases end.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DEMON_BERSERKER: CardDef = Token::DemonBerserkerToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::TheBloodskyMassacre
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &DEMON_BERSERKER, 1)),
        Ability::chapter(2).effect(&grant_trigger(3)),
        Ability::chapter(3).effect(&Effect::Mana(ManaGain::Kept {
            player: Players::You,
            color: ManaColor::Red,
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Berserker),
                Filter::Whose(&Players::You),
            ]))),
            until: Duration::EndOfTurn,
        })),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Berserker)),
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card()
    .creating(&[&DEMON_BERSERKER]);
