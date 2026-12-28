// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Machinations {2}{U}
//! Instant
//!
//! Until end of turn, you may activate loyalty abilities of Jace planeswalkers you control on any
//! player's turn any time you could cast an instant.
//! Empower Jace 8. (Put eight loyalty counters on a Jace token you control. If you don't control
//! one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a
//! card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A token that this spell creates is one of the planeswalkers it is about, because the effect
/// changes the rules and no planeswalker's characteristics ([CR 611.2c]): "it can affect objects
/// that weren't affected when that continuous effect began."
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
static JACES_AT_INSTANT_SPEED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::ActivateLoyaltyAbilities(permanents(Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Subtype(Subtype::Jace),
        yours(),
    ]))),
    when: When::AsInstant,
};

pub static CARD: CardDef = Printed::JacesMachinations
    .abilities(&[Ability::spell().effect(&sequence(&[
        change_rule(&JACES_AT_INSTANT_SPEED, Duration::EndOfTurn),
        empower_jace(Amount::Fixed(8)),
    ]))])
    .card()
    .creating(&[&JACE_TOKEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::JacesMachinations;
    const I: &str = Card::Island;
    const TOKEN: &str = JACE_TOKEN.name;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The new Jace token draws a card on the opponent's turn it was created")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[SPELL])
            .battlefield(P0, &[I; 3])
            .library(P0, &[I, I])
            .actions(&[
                ME.casts(SPELL),
                ME.has_loyalty(TOKEN, 8),
                // Still the opponent's turn, outside any main phase.
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.activates(TOKEN, 1),
                ME.has_loyalty(TOKEN, 5),
                advance_to(2, TurnStep::End),
                ME.has(Zone::Hand, I, 1),
            ]),
        Scenario::new("A Jace card activates in combat after Jace's Machinations")
            .hand(P0, &[SPELL])
            .battlefield(P0, &[I, I, I, Prop::Planeswalker, Prop::Vanilla])
            .library(P0, &[I, I])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.has_loyalty(Prop::Planeswalker, 3),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.activates(Prop::Planeswalker, 2),
                ME.has_loyalty(Prop::Planeswalker, 2),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
    ];
}
