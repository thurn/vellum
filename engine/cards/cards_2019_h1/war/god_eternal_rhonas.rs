// Generated from the card store by `just card header`: notes go below the end marker.
//! God-Eternal Rhonas {3}{G}{G}
//! Legendary Creature — Zombie God, 5/5
//!
//! Deathtouch
//! When God-Eternal Rhonas enters, double the power of each other creature you control until end of
//! turn. Those creatures gain vigilance until end of turn.
//! When God-Eternal Rhonas dies or is put into exile from the battlefield, you may put it into its
//! owner's library third from the top.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GodEternalRhonas
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        when_enters(&sequence(&[
            modify(
                Objects::Other(&permanents(creature_you_control())),
                &[Modification::MultiplyPt {
                    factor: 2,
                    power: true,
                    toughness: false,
                }],
                Duration::EndOfTurn,
            ),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::triggered(&Trigger::of(
            TriggerEvent::DiesOrExiled,
            vellum_card::Subject::This,
        ))
        .effect(&may(
            you(),
            &put_into_library(
                // The card is in one of the two zones, wherever it went as it left.
                Objects::And(
                    &Objects::TriggeredOnIn(Zone::Graveyard),
                    &Objects::TriggeredOnIn(Zone::Exile),
                ),
                LibraryPosition::FromTop(3),
            ),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RHONAS: &str = Card::GodEternalRhonas;

    pub const SCENARIOS: &[Scenario] = &[
        // The generated scenarios only kill Rhonas. Exiled, the card is in the other zone the
        // trigger looks in.
        Scenario::new("God-Eternal Rhonas is found in exile and put third from the top")
            .library(P0, &[Card::Island; 4])
            .hand(P0, &[Card::SwordsToPlowshares])
            .battlefield(P0, &[RHONAS, Card::Plains])
            .actions(&[
                ME.casts(Card::SwordsToPlowshares),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Exile, RHONAS, 0),
                ME.library_top(&[Card::Island, Card::Island, RHONAS]),
            ])
            .interaction(&[Card::SwordsToPlowshares]),
    ];
}
