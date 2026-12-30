// Generated from the card store by `just card header`: notes go below the end marker.
//! Vihaan, Goldwaker {R}{W}{B}
//! Legendary Creature — Dwarf Warlock, 3/3
//!
//! Other outlaws you control have vigilance and haste. (Assassins, Mercenaries, Pirates, Rogues,
//! and Warlocks are outlaws.)
//! At the beginning of combat on your turn, you may have Treasures you control become 3/3 Construct
//! Assassin artifact creatures in addition to their other types until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VihaanGoldwaker
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Assassin),
                    Filter::Subtype(Subtype::Mercenary),
                    Filter::Subtype(Subtype::Pirate),
                    Filter::Subtype(Subtype::Rogue),
                    Filter::Subtype(Subtype::Warlock),
                ]),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::VIGILANCE.union(Keywords::HASTE),
            )],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(&may(
            you(),
            &modify(
                permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Subtype(Subtype::Treasure),
                ])),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::AddSubtype(Subtype::Construct),
                    Modification::AddSubtype(Subtype::Assassin),
                ],
                Duration::EndOfTurn,
            ),
        )),
    ])
    .card();
