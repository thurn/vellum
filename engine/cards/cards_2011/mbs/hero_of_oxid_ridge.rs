// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero of Oxid Ridge {2}{R}{R}
//! Creature — Human Knight, 4/2
//!
//! Haste
//! Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end
//! of turn.)
//! Whenever this creature attacks, creatures with power 1 or less can't block this turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeroOfOxidRidge
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::battle_cry(),
        whenever_attacks(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    power_at_most(1),
                ]))),
                when: When::Never,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HERO: &str = Card::HeroOfOxidRidge;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "an opponent's creature with power 1 or less can't block the turn the Hero attacks",
    )
    .battlefield(P0, &[HERO])
    .battlefield(P1, &[Prop::Vanilla, Prop::ColorlessCreature])
    .library(P0, &[Card::Island, Card::Island])
    .at(2, P1, TurnStep::PostcombatMain)
    .actions(&[
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(HERO),
        ME.chooses(DecisionKind::TriggerOrder, HERO),
        Resolve,
        Resolve,
        ME.passes(),
        THEM.deciding(DecisionKind::Blocker, 2),
        THEM.answers(DecisionKind::Blocker, Pick::Done),
        advance_to(3, TurnStep::EndOfCombat),
        THEM.life(16),
    ])];
}
