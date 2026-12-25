// Generated from the card store by `just card header`: notes go below the end marker.
//! Far Traveler {2}{W}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "At the beginning of your end step, exile up to one target
//! tapped creature you control, then return it to the battlefield under its owner's control."
// End of the generated card header.
// Provisional (unread 51956a42b753, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FarTraveler
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Tapped,
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield(those())),
            ])),
    ])
    .card();
