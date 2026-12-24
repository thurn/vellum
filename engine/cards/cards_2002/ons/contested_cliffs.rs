// Generated from the card store by `just card header`: notes go below the end marker.
//! Contested Cliffs
//! Land
//!
//! {T}: Add {C}.
//! {R}{G}, {T}: Target Beast creature you control fights target creature an opponent controls.
//! (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (unread 3b3738af1467, rulings, ui): `just set debt` says what is left to settle.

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
