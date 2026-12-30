// Generated from the card store by `just card header`: notes go below the end marker.
//! Peace Talks {1}{W}
//! Sorcery
//!
//! This turn and next turn, creatures can't attack, and players and permanents can't be the targets
//! of spells or activated abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES_CANT_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Attack(permanents(creature())),
    when: When::Never,
};

const CANT_BE_TARGETED: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::TargetWithSpellsOrActivated,
    when: When::Never,
};

pub static CARD: CardDef = Printed::PeaceTalks
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ChangeRule {
            rule: &CREATURES_CANT_ATTACK,
            duration: Duration::EndOfNextTurn,
        },
        Effect::ChangeRule {
            rule: &CANT_BE_TARGETED,
            duration: Duration::EndOfNextTurn,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TALKS: &str = Card::PeaceTalks;
    const TIM: &str = Card::ProdigalSorcerer;
    const KAVU: &str = Card::FlametongueKavu;
    const BEARS: &str = Prop::GreenCreature;

    /// P0 casts Peace Talks in the main phase of the first turn, and each player has a creature
    /// with an activated ability that targets.
    const TALKING: Scenario = Scenario::setup()
        .interaction(&[TIM])
        .battlefield(P0, &[Card::Plains, Card::Plains, TIM])
        .hand(P0, &[TALKS])
        .battlefield(P1, &[TIM, BEARS])
        .library(P0, &[Card::Island, Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        TALKING
            .titled("activated abilities can't target in this turn and the next, whoever takes it")
            .actions(&[
                ME.can_activate(TIM, true),
                ME.casts(TALKS),
                Resolve,
                ME.can_activate(TIM, false),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.can_activate(TIM, false),
                advance_to(3, TurnStep::PrecombatMain),
                ME.can_activate(TIM, true),
            ]),
        TALKING
            .titled("a creature attacks again in the turn after the next")
            .battlefield(P0, &[Card::Plains, Card::Plains, BEARS])
            .interaction(&[])
            .battlefield(P1, &[Card::Forest])
            .actions(&[
                ME.casts(TALKS),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.life(20),
                THEM.life(20),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(3, TurnStep::EndOfCombat),
                THEM.life(18),
            ]),
        TALKING
            .titled("an extra turn is the next turn")
            .interaction(&[TIM, Card::TimeWalk])
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Island, Card::Island, TIM],
            )
            .hand(P0, &[TALKS, Card::TimeWalk])
            .actions(&[
                ME.casts(Card::TimeWalk),
                Resolve,
                ME.casts(TALKS),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                ME.can_activate(TIM, false),
                advance_to(3, TurnStep::PrecombatMain),
                THEM.can_activate(TIM, true),
            ]),
        TALKING
            .titled("a triggered ability can still target a creature")
            .interaction(&[TIM, KAVU])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[TALKS, KAVU])
            .actions(&[
                ME.casts(TALKS),
                Resolve,
                ME.casts(KAVU),
                Resolve,
                ME.targets(BEARS),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];
}
