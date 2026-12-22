// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunted Hellride {1}{U}{B}
//! Artifact — Vehicle, 3/3
//!
//! Whenever you attack, target creature you control gets +1/+0 and gains deathtouch until end of
//! turn. Untap it.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft f96d125c968e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HauntedHellride
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 0),
                        Modification::AddKeywords(Keywords::DEATHTOUCH),
                    ],
                    Duration::EndOfTurn,
                ),
                Effect::Untap(target()),
            ])),
        Ability::crew(1),
    ])
    .card();
