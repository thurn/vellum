// Generated from the card store by `just card header`: notes go below the end marker.
//! Scars of the Veteran {4}{W}
//! Instant
//!
//! You may exile a white card from your hand rather than pay this spell's mana cost.
//! Prevent the next 7 damage that would be dealt to any target this turn. If it's a creature, put a
//! +0/+1 counter on it for each 1 damage prevented this way at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarsOfTheVeteran
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_to_any_target_then(7, 1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&delay_prevented(2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&counters_for_prevented(CounterKind::PlusZeroPlusOne)),
    ])
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::exile(
            1,
            Zone::Hand,
            Filter::Colors(Colors::WHITE),
        )],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCARS: &str = Card::ScarsOfTheVeteran;
    const BOLT: &str = Card::LightningBolt;
    const CREATURE: &str = Prop::Vanilla;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("damage prevented twice gives its total in counters at the end step")
            .interaction(&[Card::LightningBolt])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, CREATURE])
            .battlefield(P1, &[Card::Mountain; 2])
            .hand(P0, &[SCARS])
            .hand(P1, &[BOLT, BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets(CREATURE),
                THEM.passes(),
                ME.casts(SCARS),
                ME.targets(CREATURE),
                Resolve,
                Resolve,
                THEM.casts(BOLT),
                THEM.targets(CREATURE),
                Resolve,
                ME.controls(CREATURE, 1),
                advance_to(2, TurnStep::End),
                Resolve,
                ME.counters(CREATURE, CounterKind::PlusZeroPlusOne, 6),
            ]),
        Scenario::new("a player gets the shield and no counters")
            .interaction(&[Card::LightningBolt])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[PLAINS; 5])
            .battlefield(P1, &[Card::Mountain])
            .hand(P0, &[SCARS])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.casts(SCARS),
                ME.targets_player(ME),
                Resolve,
                ME.life(20),
                advance_to(3, TurnStep::Upkeep),
            ]),
    ];
}
