// Generated from the card store by `just card header`: notes go below the end marker.
//! Contested Cliffs
//! Land
//!
//! {T}: Add {C}.
//! {R}{G}, {T}: Target Beast creature you control fights target creature an opponent controls.
//! (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Phase draft 3b3738af1467: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContestedCliffs
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{R}{G}"), &[CostPart::TAP]))
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Beast),
                        Filter::Whose(&Players::You),
                    ]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ),
            ])
            .effect(&fight(target(), nth_target(1))),
    ])
    .card();
