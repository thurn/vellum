// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadlock Trap {3}
//! Artifact
//!
//! This artifact enters tapped.
//! When this artifact enters, you get {E}{E} (two energy counters).
//! {T}, Pay {E}: Tap target creature or planeswalker. Its activated abilities can't be activated
//! this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadlockTrap
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 1),
        ]))
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE.union(Types::PLANESWALKER),
        )))
        .effect(&sequence(&[
            Effect::Tap(target()),
            Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::EachPlayer,
                    what: Governed::ActivateAbilitiesOf(target()),
                    when: When::Never,
                },
                duration: Duration::EndOfTurn,
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The ban lasts until the turn ends.
        Scenario::new("Deadlock Trap stops an ability until the turn ends")
            .interaction(&[Card::ShivanDragon, Card::LightningBolt])
            .battlefield(P0, &[Card::DeadlockTrap])
            .battlefield(P1, &[Card::ShivanDragon, Card::Mountain])
            // The instant keeps priority for its player in the turn the ban lasts.
            .hand(P1, &[Card::LightningBolt])
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Energy,
                    count: 1,
                }],
            )
            .actions(&[
                ME.activates(Card::DeadlockTrap, 2),
                Resolve,
                THEM.tapped(Card::ShivanDragon, 1),
                stack(0),
                ME.passes(),
                THEM.can_activate(Card::ShivanDragon, false),
                advance_to(2, TurnStep::Upkeep),
                THEM.can_activate(Card::ShivanDragon, true),
            ]),
    ];
}
