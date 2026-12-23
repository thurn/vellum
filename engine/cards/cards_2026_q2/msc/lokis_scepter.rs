// Generated from the card store by `just card header`: notes go below the end marker.
//! Loki's Scepter {2}{R}
//! Legendary Artifact
//!
//! When Loki's Scepter enters, gain control of target creature until end of turn. Untap that
//! creature. Until end of turn, it becomes a Villain in addition to its other types and gains
//! haste.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 457b595c20d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LokisScepter
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[
                        Modification::AddSubtype(Subtype::Villain),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
