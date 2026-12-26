// Generated from the card store by `just card header`: notes go below the end marker.
//! Meteor Swarm {X}{R}{R}{R}
//! Sorcery
//!
//! Meteor Swarm deals 8 damage divided as you choose among X target creatures and/or planeswalkers.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeteorSwarm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&deal_divided(8))])
    .card();
