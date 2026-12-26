// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyx Herald {2}{G}
//! Enchantment Creature — Centaur Shaman, 2/3
//!
//! At the beginning of combat on your turn, target enchanted creature or enchantment creature you
//! control gets +1/+1 and gains trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NyxHerald
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Enchanted { ours: false },
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::ENCHANTMENT),
                            Filter::Types(Types::CREATURE),
                        ]),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
