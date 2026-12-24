// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandler {4}{R}
//! Legendary Creature — Human Rogue, 3/3
//!
//! {R}{R}{R}, {T}: Destroy target artifact creature.
// End of the generated card header.
// Provisional (unread d59f43526807, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chandler
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}{R}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
