// Generated from the card store by `just card header`: notes go below the end marker.
//! Cityscape Leveler {8}
//! Artifact Creature — Construct, 8/8
//!
//! Trample
//! When you cast this spell and whenever this creature attacks, destroy up to one target nonland
//! permanent. Its controller creates a tapped Powerstone token.
//! Unearth {8}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

const CAST_OR_ATTACKS: Trigger = Trigger::CAST.also(&Trigger::ATTACKS);

pub static CARD: CardDef = Printed::CityscapeLeveler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&CAST_OR_ATTACKS)
            .in_zones(ZoneSet::STACK.union(ZoneSet::BATTLEFIELD))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&sequence(&[
                destroy(target()),
                create_tapped_tokens(controller_of(nth_target(0)), &POWERSTONE, 1),
            ])),
        Ability::unearth(mana("{8}"), 2),
        Ability::unearth_exile(),
    ])
    .card()
    .creating(&[&POWERSTONE]);
