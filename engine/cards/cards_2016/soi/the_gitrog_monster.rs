// Generated from the card store by `just card header`: notes go below the end marker.
//! The Gitrog Monster {3}{B}{G}
//! Legendary Creature — Frog Horror, 6/6
//!
//! Deathtouch
//! At the beginning of your upkeep, sacrifice The Gitrog Monster unless you sacrifice a land.
//! You may play an additional land on each of your turns.
//! Whenever one or more land cards are put into your graveyard from anywhere, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheGitrogMonster
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::LAND))]),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                    vellum_card::Subject::A(Filter::Types(Types::LAND)),
                )
                .whose(Players::You)
                .batched()
            },
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
