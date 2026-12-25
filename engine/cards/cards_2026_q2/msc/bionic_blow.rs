// Generated from the card store by `just card header`: notes go below the end marker.
//! Bionic Blow {X}{R}{R}
//! Sorcery
//!
//! Target creature you control gets +X/+0 until end of turn. Then it deals damage equal to its
//! power to up to one other target creature.
// End of the generated card header.
// Provisional (unread 7f44fc2337af, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BionicBlow
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).distinct(),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::plus_pt_by(&Amount::X, &Amount::Fixed(0))],
                Duration::EndOfTurn,
            ),
            damage_from(
                nth_target(0),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(nth_target(0)),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card();
