// Generated from the card store by `just card header`: notes go below the end marker.
//! Crowd of True Believers {W}
//! Creature — Human Citizen, 1/2
//!
//! {T}: Target creature you control that's attacking alone gets +1/+0 until end of turn. You gain 1
//! life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrowdOfTrueBelievers
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            yours(),
            Filter::AttackingAlone,
        ])))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            gain_life(you(), 1),
        ]))])
    .card();
