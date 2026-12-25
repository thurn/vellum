// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver Deputy {2}
//! Artifact Creature — Mercenary, 1/2
//!
//! When this creature enters, you may search your library for a basic land card or a Desert card,
//! reveal it, then shuffle and put it on top.
//! {T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverDeputy
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Filter::Subtype(Subtype::Desert),
                ]),
                Found::RevealOnTopAfterShuffle,
            ),
        )),
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
