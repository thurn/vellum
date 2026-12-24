// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Might {X}{G}
//! Sorcery
//!
//! Target creature you control gets +X/+X until end of turn. Then it fights up to one target
//! creature you don't control. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalMight
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Not(&yours())]),
            ),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::plus_pt_by(&Amount::X, &Amount::X)],
                Duration::EndOfTurn,
            ),
            fight(target(), nth_target(1)),
        ]))])
    .card();
