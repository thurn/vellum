// Generated from the card store by `just card header`: notes go below the end marker.
//! Basilica Skullbomb {1}
//! Artifact
//!
//! {1}, Sacrifice this artifact: Draw a card.
//! {2}{W}, Sacrifice this artifact: Target creature you control gets +2/+2 and gains flying until
//! end of turn. Draw a card. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 45e208088625: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasilicaSkullbomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 2),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                    Duration::EndOfTurn,
                ),
                draw(you(), 1),
            ])),
    ])
    .card();
