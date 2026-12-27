// Generated from the card store by `just card header`: notes go below the end marker.
//! Luminate Primordial {5}{W}{W}
//! Creature — Avatar, 4/7
//!
//! Vigilance
//! When this creature enters, for each opponent, exile up to one target creature that player
//! controls and that player gains life equal to its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LuminatePrimordial
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .for_each_opponent(),
        )
        .effect(&for_each_object(
            target(),
            &sequence(&[
                exile(Objects::Each),
                Effect::GainLife {
                    player: controller_of(Objects::Each),
                    amount: Amount::Power(Objects::Each),
                },
            ]),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRIMORDIAL: &str = Card::LuminatePrimordial;
    const BEARS: &str = Prop::Vanilla;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Luminate Primordial exiles a creature and its controller gains its power",
    )
    .hand(P0, &[PRIMORDIAL])
    .battlefield(
        P0,
        &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
    )
    .battlefield(P1, &[BEARS])
    .actions(&[
        ME.casts(PRIMORDIAL),
        Resolve,
        ME.target_count(1),
        Resolve,
        THEM.has(Zone::Exile, BEARS, 1),
        THEM.life(22),
        ME.life(20),
    ])];
}
