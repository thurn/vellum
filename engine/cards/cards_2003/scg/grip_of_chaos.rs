// Generated from the card store by `just card header`: notes go below the end marker.
//! Grip of Chaos {4}{R}{R}
//! Enchantment
//!
//! Whenever a spell or ability is put onto the stack, if it has a single target, reselect its
//! target at random. (Select from among all legal targets.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RESELECT: Effect = Effect::OnStack(StackEffect::ChangeTargets {
    of: Objects::TriggeredOn,
    how: TargetChange::ReselectAtRandom,
});

pub static CARD: CardDef = Printed::GripOfChaos
    .abilities(&[Ability::triggered(&Trigger::PUT_ONTO_STACK)
        .only_if(&Condition::HasSingleTarget(Objects::TriggeredOn))
        .effect(&RESELECT)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GRIP: &str = Card::GripOfChaos;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A target with no other legal one stays as it is")
                .battlefield(P0, &[GRIP, Card::Island, Card::Island, Card::Island])
                .battlefield(P1, &[Prop::GreenCreature])
                .hand(P0, &[Prop::Removal])
                .actions(&[
                    ME.casts(Prop::Removal),
                    Resolve,
                    Resolve,
                    ME.controls(GRIP, 1),
                    THEM.controls(Prop::GreenCreature, 0),
                ]),
        ];
}
