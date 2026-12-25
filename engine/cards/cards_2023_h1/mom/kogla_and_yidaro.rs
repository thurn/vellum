// Generated from the card store by `just card header`: notes go below the end marker.
//! Kogla and Yidaro {2}{R}{R}{G}{G}
//! Legendary Creature — Ape Dinosaur Turtle, 7/7
//!
//! When Kogla and Yidaro enters, choose one —
//! • It gains trample and haste until end of turn.
//! • It fights target creature you don't control.
//! {2}{R}{G}, Discard this card: Destroy up to one target artifact or enchantment. Shuffle this
//! card into your library from your graveyard, then draw a card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KoglaAndYidaro
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    this(),
                    &[Modification::AddKeywords(
                        Keywords::TRAMPLE.union(Keywords::HASTE),
                    )],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(
                &fight(this(), target()),
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]))],
            ),
        ])),
        Ability::activated(Cost::of(mana("{2}{R}{G}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&sequence(&[
                destroy(target()),
                shuffle_into(you(), this()),
                draw(you(), 1),
            ])),
    ])
    .card();
