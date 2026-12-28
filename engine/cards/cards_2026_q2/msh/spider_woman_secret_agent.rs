// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Woman, Secret Agent {3}{W/U}
//! Legendary Creature — Spider Human Spy Hero, 1/4
//!
//! Flash
//! When Spider-Woman enters, tap target creature an opponent controls. That creature can't become
//! untapped for as long as you control Spider-Woman.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderWomanSecretAgent
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::CantUntap(target()),
                    when: When::AsUsual,
                },
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::Name),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPIDER_WOMAN: &str = Card::SpiderWomanSecretAgent;
    const HELD: &str = Prop::GreenCreature;
    const REFOCUS: &str = Card::Refocus;
    const FOUR_ISLANDS: &[&str] = &[Card::Island, Card::Island, Card::Island, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("An effect can't untap the creature that Spider-Woman holds")
            .interaction(&[REFOCUS])
            .battlefield(P0, FOUR_ISLANDS)
            .battlefield(P1, &[HELD, Card::Island, Card::Island])
            .hand(P0, &[SPIDER_WOMAN])
            .hand(P1, &[REFOCUS])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(SPIDER_WOMAN),
                Resolve,
                Resolve,
                THEM.tapped(HELD, 1),
                ME.passes(),
                THEM.casts(REFOCUS),
                THEM.targets(HELD),
                THEM.has(Zone::Graveyard, REFOCUS, 1),
                THEM.tapped(HELD, 1),
            ]),
        Scenario::new("The creature untaps again once Spider-Woman has left")
            .battlefield(P0, FOUR_ISLANDS)
            .battlefield(P1, &[HELD, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[SPIDER_WOMAN])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(SPIDER_WOMAN),
                Resolve,
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Removal),
                ME.controls(SPIDER_WOMAN, 0),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(HELD, 0),
            ]),
    ];
}
