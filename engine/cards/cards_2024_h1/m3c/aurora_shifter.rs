// Generated from the card store by `just card header`: notes go below the end marker.
//! Aurora Shifter {1}{U}
//! Creature — Shapeshifter, 1/3
//!
//! Whenever this creature deals combat damage to a player, you get that many {E}.
//! At the beginning of combat on your turn, you may pay {E}{E}. When you do, this creature becomes
//! a copy of another target creature you control, except it has this ability and "Whenever this
//! creature deals combat damage to a player, you get that many {E}."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COMBAT_DAMAGE: Ability = Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
    .effect(&Effect::AddPlayerCounters {
        player: you(),
        kind: CounterKind::Energy,
        count: Amount::Carried,
    });

/// The reflexive ability it makes is ability 2 of this face, which stays the face that a copy's
/// granted ability reads, so the copy can shift again.
const BEGIN_COMBAT: Ability =
    Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
        &sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 2)],
                ),
            ),
            reflexive(Condition::Did, 2),
        ]),
    );

pub static CARD: CardDef = Printed::AuroraShifter
    .abilities(&[
        COMBAT_DAMAGE,
        BEGIN_COMBAT,
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&become_copy_except(this(), target(), ExceptIx::new(0))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .excepts(&[CopyException(&[
        CopyChange::Has(GrantIx::new(0)),
        CopyChange::Has(GrantIx::new(1)),
    ])])
    .grants(&[BEGIN_COMBAT, COMBAT_DAMAGE])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIFTER: &str = Card::AuroraShifter;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Aurora Shifter keeps both abilities as a copy and shifts again on a later turn",
    )
    .battlefield(P0, &[SHIFTER, BEARS, GIANT])
    .player_counters(
        P0,
        &[Counters {
            kind: CounterKind::Energy,
            count: 2,
        }],
    )
    .library(P0, &[Card::Island, Card::Island])
    .library(P1, &[Card::Island, Card::Island])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Resolve,
        ME.yes(),
        ME.targets(BEARS),
        Resolve,
        ME.has(Zone::Battlefield, BEARS, 2),
        ME.player_counters(CounterKind::Energy, 0),
        ME.passes(),
        ME.attacks_with(BEARS),
        ME.done_attacking(),
        advance_to(1, TurnStep::CombatDamage),
        Resolve,
        THEM.life(18),
        ME.player_counters(CounterKind::Energy, 2),
        advance_to(3, TurnStep::BeginningOfCombat),
        Resolve,
        ME.yes(),
        ME.targets(GIANT),
        Resolve,
        ME.has(Zone::Battlefield, GIANT, 2),
        ME.has(Zone::Battlefield, BEARS, 1),
        ME.player_counters(CounterKind::Energy, 0),
    ])];
}
