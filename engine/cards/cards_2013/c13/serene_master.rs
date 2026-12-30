// Generated from the card store by `just card header`: notes go below the end marker.
//! Serene Master {1}{W}
//! Creature — Human Monk, 0/2
//!
//! Whenever this creature blocks, exchange its power and the power of target creature it's blocking
//! until end of combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLOCKED_BY_THIS: Filter = Filter::All(&[
    creature(),
    Filter::InCombatWith(CombatSide::BlockedBy, &this()),
]);

/// The other creature's power is read before either changes. Nothing is exchanged if this
/// creature has left the battlefield.
const EXCHANGE: Effect = if_then(
    Condition::OnBattlefield(this()),
    &with_saved_count(
        &Amount::Power(this()),
        &sequence(&[
            modify(
                this(),
                &[Modification::SetBasePower(&Amount::Power(target()))],
                Duration::EndOfCombat,
            ),
            modify(
                target(),
                &[Modification::SetBasePower(&Amount::Carried)],
                Duration::EndOfCombat,
            ),
        ]),
    ),
);

pub static CARD: CardDef = Printed::SereneMaster
    .abilities(&[Ability::triggered(&Trigger::BLOCKS)
        .target(&TargetSpec::permanent(BLOCKED_BY_THIS))
        .effect(&EXCHANGE)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MASTER: &str = Card::SereneMaster;
    const BEARS: &str = Prop::GreenCreature;
    const HYDROSURGE: &str = Card::Hydrosurge;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a 0/2 Master takes the attacker's power and gives it none")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[MASTER])
            .battlefield(P1, &[BEARS])
            .actions(&[
                THEM.attacks_with(BEARS),
                ME.chooses(DecisionKind::Blocker, MASTER),
                Resolve,
                ME.pt(MASTER, 2, 2),
                THEM.pt(BEARS, 0, 2),
                advance_to(2, TurnStep::EndOfCombat),
                ME.controls(MASTER, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
        Scenario::new("a negative power is exchanged as it is")
            .interaction(&[HYDROSURGE])
            .at(2, P1, TurnStep::BeginningOfCombat)
            .hand(P0, &[HYDROSURGE])
            .battlefield(P0, &[MASTER, Card::Island])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.passes(),
                THEM.attacks_with(BEARS),
                ME.passes(),
                ME.chooses(DecisionKind::Blocker, MASTER),
                ME.casts(HYDROSURGE),
                ME.targets(MASTER),
                Resolve,
                ME.pt(MASTER, -3, 2),
                THEM.pt(BEARS, -5, 2),
            ]),
    ];
}
