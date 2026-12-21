// Generated from the card store by `just card header`: notes go below the end marker.
//! Samut, Tyrant Smasher {2}{R/G}{R/G}
//! Legendary Planeswalker — Samut, loyalty 5
//!
//! Creatures you control have haste.
//! −1: Target creature gets +2/+1 and gains haste until end of turn. Scry 1.
// End of the generated card header.
// Phase draft 348fa275418c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamutTyrantSmasher
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 1),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::EndOfTurn,
                ),
                scry(you(), 1),
            ])),
    ])
    .card();
