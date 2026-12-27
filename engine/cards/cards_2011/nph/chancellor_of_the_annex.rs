// Generated from the card store by `just card header`: notes go below the end marker.
//! Chancellor of the Annex {4}{W}{W}{W}
//! Creature — Phyrexian Angel, 5/6
//!
//! You may reveal this card from your opening hand. If you do, when each opponent casts their first
//! spell of the game, counter that spell unless that player pays {1}.
//! Flying
//! Whenever an opponent casts a spell, counter it unless that player pays {1}.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FIRST_SPELL: Trigger = Trigger::casts(Players::ThatPlayer, Filter::Any).next();

const COUNTER_UNLESS_PAID: Effect =
    unless_pays(&counter(Objects::TriggeredOn), that_player(), mana("{1}"));

pub static CARD: CardDef = Printed::ChancellorOfTheAnnex
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &sequence(&[reveal(this()), delay_about(1, Players::EachOpponent)]),
        }),
        Ability::triggered(&FIRST_SPELL).effect(&COUNTER_UNLESS_PAID),
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .effect(&COUNTER_UNLESS_PAID),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHANCELLOR: &str = Card::ChancellorOfTheAnnex;
    const PLAINS: &str = Card::Plains;
    const SPELL: &str = Prop::Artifact;

    const REVEALED: &[&str] = &[
        CHANCELLOR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
    ];
    const TWO_REVEALED: &[&str] = &[
        CHANCELLOR, CHANCELLOR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
    ];
    /// An opening hand with spells that cost {W}, for the other player.
    const SPELLS: &[&str] = &[
        SPELL, SPELL, SPELL, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
    ];

    const I_KEEP: Action = ME.answers(DecisionKind::KeepOrMulligan, Pick::Keep);
    const THEY_KEEP: Action = THEM.answers(DecisionKind::KeepOrMulligan, Pick::Keep);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a revealed Chancellor counters only the first spell an opponent casts")
            .pregame(P0)
            .library(P0, REVEALED)
            .library(P1, SPELLS)
            .actions(&[
                I_KEEP,
                THEY_KEEP,
                ME.picks_up_to(CHANCELLOR),
                ME.has(Zone::Hand, CHANCELLOR, 1),
                advance_to(1, TurnStep::PrecombatMain),
                ME.plays(PLAINS),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.plays(PLAINS),
                THEM.casts(SPELL),
                stack(2),
                Resolve,
                THEM.has(Zone::Graveyard, SPELL, 1),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.casts(SPELL),
                stack(1),
                Resolve,
                THEM.controls(SPELL, 1),
            ]),
        Scenario::new("a Chancellor revealed on the draw watches the first turn's spell")
            .pregame(P1)
            .library(P0, REVEALED)
            .library(P1, SPELLS)
            .actions(&[
                THEY_KEEP,
                I_KEEP,
                ME.picks_up_to(CHANCELLOR),
                advance_to(1, TurnStep::PrecombatMain),
                THEM.plays(PLAINS),
                THEM.casts(SPELL),
                Resolve,
                THEM.has(Zone::Graveyard, SPELL, 1),
            ]),
        Scenario::new("a Chancellor kept hidden in the opening hand counters nothing")
            .pregame(P1)
            .library(P0, REVEALED)
            .library(P1, SPELLS)
            .actions(&[
                THEY_KEEP,
                I_KEEP,
                ME.done_picking(),
                advance_to(1, TurnStep::PrecombatMain),
                THEM.plays(PLAINS),
                THEM.casts(SPELL),
                stack(1),
                Resolve,
                THEM.controls(SPELL, 1),
            ]),
        // The controller's own spell doesn't use up the ability or trigger it.
        Scenario::new("a revealed Chancellor ignores its owner's own first spell")
            .pregame(P0)
            .library(
                P0,
                &[
                    CHANCELLOR, SPELL, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
                ],
            )
            .library(P1, SPELLS)
            .actions(&[
                I_KEEP,
                THEY_KEEP,
                ME.picks_up_to(CHANCELLOR),
                advance_to(1, TurnStep::PrecombatMain),
                ME.plays(PLAINS),
                ME.casts(SPELL),
                stack(1),
                Resolve,
                ME.controls(SPELL, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.plays(PLAINS),
                THEM.casts(SPELL),
                Resolve,
                THEM.has(Zone::Graveyard, SPELL, 1),
            ]),
        Scenario::new("an opponent pays {1} for each of two revealed Chancellors")
            .pregame(P1)
            .library(P0, TWO_REVEALED)
            .library(P1, SPELLS)
            .actions(&[
                THEY_KEEP,
                I_KEEP,
                ME.picks_up_to(CHANCELLOR),
                ME.picks_up_to(CHANCELLOR),
                advance_to(1, TurnStep::PrecombatMain),
                THEM.plays(PLAINS),
                advance_to(2, TurnStep::PrecombatMain),
                ME.plays(PLAINS),
                advance_to(3, TurnStep::PrecombatMain),
                THEM.plays(PLAINS),
                advance_to(4, TurnStep::PrecombatMain),
                ME.plays(PLAINS),
                advance_to(5, TurnStep::PrecombatMain),
                THEM.plays(PLAINS),
                THEM.casts(SPELL),
                stack(3),
                Resolve,
                THEM.yes(),
                Resolve,
                THEM.yes(),
                THEM.tapped(PLAINS, 3),
                Resolve,
                THEM.controls(SPELL, 1),
            ]),
        Scenario::new("a Chancellor on the battlefield counters each spell not paid for")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[CHANCELLOR])
            .battlefield(P1, &[PLAINS, PLAINS, PLAINS])
            .hand(P1, &[SPELL, SPELL])
            .actions(&[
                THEM.casts(SPELL),
                Resolve,
                THEM.yes(),
                Resolve,
                THEM.controls(SPELL, 1),
                THEM.casts(SPELL),
                Resolve,
                THEM.has(Zone::Graveyard, SPELL, 1),
            ]),
    ];
}
