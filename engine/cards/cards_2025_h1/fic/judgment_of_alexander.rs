// Generated from the card store by `just card header`: notes go below the end marker.
//! Judgment of Alexander {2}{W}
//! Instant
//!
//! Prevent all damage that would be dealt to you this turn by sources your opponents control.
//! Whenever damage from a creature is prevented this way, each commander creature you control deals
//! damage equal to its power to that creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OPPONENT_SOURCES: Filter = Filter::Whose(&Players::EachOpponent);
static YOUR_COMMANDER_CREATURES: Filter = Filter::All(&[Filter::Commander, creature(), yours()]);
const COMMANDERS: Objects = permanents(YOUR_COMMANDER_CREATURES);

pub static CARD: CardDef = Printed::JudgmentOfAlexander
    .abilities(&[
        Ability::spell().effect(&Effect::Damage(DamageInstruction::PreventDamage {
            to: Recipients::Players(you()),
            prevention: Prevention::AllFromAnySource,
            from: Some(&OPPONENT_SOURCES),
            side: PreventSide::To,
            combat_only: false,
            then: Some(AbilityIx::new(1)),
        })),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&damage_from(
            COMMANDERS,
            &Recipients::Permanents(Objects::Carried),
            Amount::Power(COMMANDERS),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JUDGMENT: &str = Card::JudgmentOfAlexander;
    const COMMANDER: &str = Prop::Flier;
    const BOLT: &str = Card::LightningBolt;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Judgment of Alexander prevents opponent bolt without queuing a trigger")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Plains; 3])
            .hand(P0, &[JUDGMENT])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Mountain])
            .actions(&[
                ME.casts(JUDGMENT),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.life(20),
                stack(0),
            ]),
        Scenario::new("Judgment of Alexander queues trigger on prevented creature combat damage")
            .format(GameFormat::Commander)
            .commander(P0, COMMANDER)
            .commander(P1, Prop::Vanilla)
            .command_zone(P1, &[Prop::Vanilla])
            .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains, COMMANDER])
            .hand(P0, &[JUDGMENT])
            .battlefield(P1, &[BEAR])
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Forest])
            .at(1, P1, TurnStep::BeginningOfCombat)
            .actions(&[
                ME.casts(JUDGMENT),
                THEM.attacks_with(BEAR),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                ME.life(40),
                THEM.controls(BEAR, 0),
            ]),
    ];
}
