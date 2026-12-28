// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Storm {1}{R}{R}
//! Instant
//!
//! Lightning Storm deals X damage to any target, where X is 3 plus the number of charge counters on
//! Lightning Storm.
//! Discard a land card: Put two charge counters on Lightning Storm. You may choose a new target for
//! it. Any player may activate this ability but only if Lightning Storm is on the stack.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::LightningStorm
    .abilities(&[
        Ability::spell()
            .where_x()
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Plus(3, &Amount::Counters(this(), CounterKind::Charge)),
            }),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(
            Types::LAND,
        ))]))
        .on_the_stack()
        .any_player()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::Charge, 2),
            Effect::OnStack(StackEffect::ChangeTargets {
                of: this(),
                how: TargetChange::ChooseNew,
            }),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STORM: &str = Card::LightningStorm;

    pub const SCENARIOS: &[Scenario] = &[
        // Its caster has priority with it on the stack, and keeps its target.
        Scenario::new("Lightning Storm's caster discards a land for two more damage")
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[STORM, Card::Island])
            .actions(&[
                ME.casts(STORM),
                ME.targets_player(THEM),
                ME.activates(STORM, 1),
                Resolve,
                ME.answers(DecisionKind::Target, Pick::Player { player: P1 }),
                Resolve,
                THEM.life(15),
                ME.has(Zone::Graveyard, Card::Island, 1),
                ME.has(Zone::Graveyard, STORM, 1),
            ]),
        // Any player may activate the ability, and whoever does chooses the new target.
        Scenario::new("An opponent discards a land to turn Lightning Storm around")
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[STORM])
            .hand(P1, &[Card::Island])
            .actions(&[
                ME.casts(STORM),
                ME.targets_player(THEM),
                THEM.activates(STORM, 1),
                Resolve,
                THEM.answers(DecisionKind::Target, Pick::Player { player: P0 }),
                Resolve,
                ME.life(15),
                THEM.life(20),
                THEM.has(Zone::Graveyard, Card::Island, 1),
            ]),
        // Both players discard a land, so it has four counters as it resolves.
        Scenario::new("Lightning Storm counts the charge counters of every activation")
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[STORM, Card::Island])
            .hand(P1, &[Card::Island])
            .actions(&[
                ME.casts(STORM),
                ME.targets_player(THEM),
                ME.activates(STORM, 1),
                Resolve,
                ME.answers(DecisionKind::Target, Pick::Player { player: P1 }),
                THEM.activates(STORM, 1),
                Resolve,
                THEM.answers(DecisionKind::Target, Pick::Player { player: P0 }),
                Resolve,
                ME.life(13),
                THEM.life(20),
            ]),
        // Cast again after Unsubstantiate returned it, it deals 3 damage.
        Scenario::new("Lightning Storm loses its charge counters as it leaves the stack")
            .interaction(&[Card::Unsubstantiate])
            .battlefield(P0, &[Card::Mountain; 6])
            .hand(P0, &[STORM, Card::Island])
            .battlefield(P1, &[Card::Island; 2])
            .hand(P1, &[Card::Unsubstantiate])
            .actions(&[
                ME.casts(STORM),
                ME.targets_player(THEM),
                ME.activates(STORM, 1),
                Resolve,
                ME.answers(DecisionKind::Target, Pick::Player { player: P1 }),
                THEM.casts(Card::Unsubstantiate),
                ME.has(Zone::Hand, STORM, 1),
                ME.casts(STORM),
                ME.targets_player(THEM),
                THEM.life(17),
            ]),
        // The ability resolves with no spell to put counters on or to change the target of.
        Scenario::new("Lightning Storm's ability does nothing once the spell is countered")
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[STORM, Card::Island])
            .battlefield(P1, &[Card::Island; 2])
            .hand(P1, &[Card::Counterspell])
            .actions(&[
                ME.casts(STORM),
                ME.targets_player(THEM),
                ME.activates(STORM, 1),
                THEM.casts(Card::Counterspell),
                ME.has(Zone::Graveyard, STORM, 1),
                THEM.life(20),
                stack(0),
            ]),
    ];
}
