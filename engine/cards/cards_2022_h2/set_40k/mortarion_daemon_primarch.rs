// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortarion, Daemon Primarch {5}{B}
//! Legendary Creature — Demon Primarch, 5/6
//!
//! Flying
//! Primarch of the Death Guard — At the beginning of your end step, you may pay {X}. If you do,
//! create X 2/2 black Astartes Warrior creature tokens with menace. X can't be greater than the
//! amount of life you lost this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ASTARTES_WARRIOR: CardDef = Token::AstartesWarriorTokenB
    .keywords(Keywords::MENACE)
    .card();

pub static CARD: CardDef = Printed::MortarionDaemonPrimarch
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may_pay_x_at_most(
                you(),
                mana("{X}"),
                &Amount::Tally(Players::You, Tally::LifeLost, Span::ThisTurn),
            ),
            if_then(
                if_you_do(),
                &create_tokens_arriving(you(), &ASTARTES_WARRIOR, Amount::ThatMany, Arrival::NONE),
            ),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Primarch of the Death Guard")])
    .card()
    .creating(&[&ASTARTES_WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MORTARION: &str = Card::MortarionDaemonPrimarch;
    /// "You draw two cards and you lose 2 life.", for {1}{B}.
    const WHISPER: &str = Card::NightsWhisper;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Mortarion makes no more Warriors than the life lost this turn")
            .interaction(&[WHISPER])
            .battlefield(
                P0,
                &[
                    MORTARION,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[WHISPER])
            .at(1, P0, TurnStep::PostcombatMain)
            .library(P0, &[Card::Island; 4])
            .actions(&[
                ME.casts(WHISPER),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                // Four Swamps are left, and 2 life was lost.
                ME.yes(),
                ME.x(2),
                ME.tapped(Card::Swamp, 4),
                ME.controls("Astartes Warrior Token", 2),
                ME.token_pt("Astartes Warrior Token", 2, 2),
            ]),
        Scenario::new("Mortarion offers nothing in a turn with no life lost")
            .battlefield(P0, &[MORTARION, Card::Swamp])
            .at(1, P0, TurnStep::PostcombatMain)
            .library(P0, &[Card::Island; 4])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls("Astartes Warrior Token", 0),
            ]),
    ];
}
