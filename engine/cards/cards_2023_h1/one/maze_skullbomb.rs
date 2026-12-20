// Generated from the card store by `just card header`: notes go below the end marker.
//! Maze Skullbomb {1}
//! Artifact
//!
//! {1}, Sacrifice this artifact: Draw a card.
//! {2}{G}, Sacrifice this artifact: Target creature you control gets +3/+3 and gains trample until
//! end of turn. Draw a card. Activate only as a sorcery.
// End of the generated card header.
// Phase draft fe4c8b807ce0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MazeSkullbomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(3, 3),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::EndOfTurn,
                ),
                draw(you(), 1),
            ])),
    ])
    .card();
