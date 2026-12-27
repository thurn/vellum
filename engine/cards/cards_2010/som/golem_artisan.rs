// Generated from the card store by `just card header`: notes go below the end marker.
//! Golem Artisan {5}
//! Artifact Creature — Golem, 3/3
//!
//! {2}: Target artifact creature gets +1/+1 until end of turn.
//! {2}: Target artifact creature gains your choice of flying, trample, or haste until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolemArtisan
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&modify_by_choice(
                target(),
                &[
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
