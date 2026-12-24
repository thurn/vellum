// Generated from the card store by `just card header`: notes go below the end marker.
//! Detention Chariot {4}{W}{W}
//! Artifact — Vehicle, 6/6
//!
//! When this Vehicle enters, exile target artifact or creature an opponent controls until this
//! Vehicle leaves the battlefield.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
//! Cycling {W} ({W}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DetentionChariot
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::crew(3),
        Ability::cycling(mana("{W}")),
    ])
    .card();
