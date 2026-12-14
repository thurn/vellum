// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of One Thousand Cuts {3}{W}{W}
//! Creature — Wall, 3/5
//!
//! Defender, flying
//! {W}: This creature can attack this turn as though it didn't have defender.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfOneThousandCuts
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&Effect::ChangeRule {
            rule: &attack_despite_defender(Objects::This),
            duration: Duration::EndOfTurn,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WALL: &str = Card::WallOfOneThousandCuts;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("activating lets Wall of One Thousand Cuts attack for 3")
            .battlefield(P0, &[WALL, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                ME.activates(WALL, 0),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(WALL),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
        Scenario::new("without activating it cannot attack")
            .battlefield(P0, &[WALL, Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.deciding(DecisionKind::Attacker, 2),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
        Scenario::new("next turn it cannot attack again without paying")
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .battlefield(P0, &[WALL, Card::Plains, Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                ME.activates(WALL, 0),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(WALL),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                // Only Prop::Vanilla and Done are offered; the waiver ended at turn 1's cleanup.
                ME.deciding(DecisionKind::Attacker, 2),
                ME.attacks_with(Prop::Vanilla),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(15),
            ]),
    ];
}
