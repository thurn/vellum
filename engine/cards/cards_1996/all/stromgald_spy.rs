// Generated from the card store by `just card header`: notes go below the end marker.
//! Stromgald Spy {3}{B}
//! Creature — Human Rogue, 2/4
//!
//! Whenever this creature attacks and isn't blocked, you may have defending player play with their
//! hand revealed for as long as this creature remains on the battlefield. If you do, this creature
//! assigns no combat damage this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StromgaldSpy
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&sequence(&[
            may(
                you(),
                &change_rule(
                    &RuleChange {
                        players: Players::DefendingPlayer,
                        what: Governed::Player(PlayerRules::HAND_REVEALED),
                        when: When::AsUsual,
                    },
                    Duration::WhileSource(SourceBound::REMAINS),
                ),
            ),
            if_then(
                if_you_do(),
                &change_rule(
                    &assigns_combat_damage(Objects::This, Assigns::Nothing),
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPY: &str = Card::StromgaldSpy;

    /// Stromgald Spy attacks a player who holds a card and isn't blocked, and its ability resolves.
    const fn unblocked(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[SPY])
            .hand(P1, &[Card::Forest])
    }

    // What a player knows is no assertion of a scenario, so a test of the rules holds that
    // (`revealed_defender` in `vellum_rules_tests`).
    pub const SCENARIOS: &[Scenario] = &[
        unblocked("Stromgald Spy that has the hand revealed assigns no combat damage").actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPY),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
            THEM.has(Zone::Hand, Card::Forest, 1),
        ]),
        unblocked("Stromgald Spy that leaves the hand hidden deals its damage").actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPY),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            Resolve,
            ME.no(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
    ];
}
