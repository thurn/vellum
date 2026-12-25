// Generated from the card store by `just card header`: notes go below the end marker.
//! Yotia Declares War {1}{R}
//! Enchantment — Saga
//!
//! Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw
//! step. Skipped chapters don't trigger. Sacrifice after III.)
//! I — Create a 0/2 colorless Thopter artifact creature token with flying named Ornithopter.
//! II — Tap any number of untapped artifacts you control. When you do, this Saga deals that much
//! damage to target creature or planeswalker.
//! III — Up to one target artifact you control becomes an artifact creature with base power and
//! toughness 4/4 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Yotia Declares War
static ORNITHOPTER: CardDef = Token::Ornithopter.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::YotiaDeclaresWar
    .keywords(Keywords::READ_AHEAD)
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &ORNITHOPTER, 1)),
        Ability::chapter(2).effect(&sequence(&[
            choose_any_number(
                you(),
                permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::Not(&Filter::Tapped),
                ])),
                Prompt::new(Purpose::Choose),
            ),
            Effect::Tap(those()),
            // It triggers even when no artifact was tapped.
            Effect::Reflexive {
                condition: None,
                ability: AbilityIx::new(3),
                carrying: Some(&Amount::ThatMany),
                object: None,
            },
        ])),
        Ability::chapter(3)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                ],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Carried,
            }),
    ])
    .card()
    .creating(&[&ORNITHOPTER]);
