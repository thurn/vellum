// Generated from the card store by `just card header`: notes go below the end marker.
//! Breathkeeper Seraph {4}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying, soulbond (You may pair this creature with another unpaired creature when either enters.
//! They remain paired for as long as you control both of them.)
//! As long as Breathkeeper Seraph is paired with another creature, each of those creatures has
//! "When this creature dies, you may return it to the battlefield under its owner's control at the
//! beginning of your next upkeep."
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreathkeeperSeraph
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::grant(0)],
        }),
        // The delayed ability the granted ability creates (ability 3).
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&may(you(), &return_to_battlefield(carried_object()))),
    ])
    .grants(&[Ability::triggered(&Trigger::DIES)
        .effect(&delay_with(3, Objects::TriggeredOnIn(Zone::Graveyard)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SERAPH: &str = Card::BreathkeeperSeraph;
    const BEAR: &str = Prop::Vanilla;
    const OTHER: &str = Prop::GreenCreature;
    const LANDS: &[&str] = &[
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        BEAR,
    ];
    /// The Seraph is cast and pairs with the creature already there.
    const PAIRED: Scenario = Scenario::new("paired")
        .interaction(&[Card::Murder])
        .hand(P0, &[SERAPH, Card::Murder])
        .battlefield(P0, LANDS)
        .library(P0, &[Card::Island, Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        PAIRED
            .titled("Breathkeeper Seraph's partner returns at your next upkeep")
            .actions(&[
                ME.casts(SERAPH),
                Resolve,
                stack(1),
                Resolve,
                ME.picks_up_to(BEAR),
                ME.casts(Card::Murder),
                ME.targets(BEAR),
                Resolve,
                Resolve,
                ME.controls(BEAR, 0),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.controls(BEAR, 1),
            ]),
        PAIRED
            .titled("Breathkeeper Seraph itself returns, and you may decline")
            .actions(&[
                ME.casts(SERAPH),
                Resolve,
                stack(1),
                Resolve,
                ME.picks_up_to(BEAR),
                ME.casts(Card::Murder),
                ME.targets(SERAPH),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                ME.controls(SERAPH, 0),
                ME.controls(BEAR, 1),
            ]),
        Scenario::new("two pairs each give their own return")
            .interaction(&[Card::Murder])
            .hand(P0, &[SERAPH, SERAPH, Card::Murder, Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    BEAR,
                    OTHER,
                ],
            )
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(SERAPH),
                Resolve,
                stack(1),
                Resolve,
                ME.picks_up_to(BEAR),
                ME.casts(SERAPH),
                Resolve,
                stack(1),
                Resolve,
                ME.picks_up_to(OTHER),
                ME.casts(Card::Murder),
                ME.targets(BEAR),
                Resolve,
                Resolve,
                ME.casts(Card::Murder),
                ME.targets(OTHER),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::End),
                THEM.passes(),
                Action::order_trigger(P0, SERAPH, 3),
                Resolve,
                ME.yes(),
                // Each unpaired Seraph may pair again with the returned creature.
                Resolve,
                ME.done_picking(),
                Resolve,
                ME.done_picking(),
                Resolve,
                ME.yes(),
                ME.controls(BEAR, 1),
                ME.controls(OTHER, 1),
            ]),
    ];
}
