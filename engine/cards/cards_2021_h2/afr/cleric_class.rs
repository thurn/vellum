// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleric Class {W}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! If you would gain life, you gain that much life plus 1 instead.
//! {3}{W}: Level 2
//! Whenever you gain life, put a +1/+1 counter on target creature you control.
//! {4}{W}: Level 3
//! When this Class becomes level 3, return target creature card from your graveyard to the
//! battlefield. You gain life equal to that creature's toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClericClass
    .abilities(&[
        Ability::replacing(&Replacement::plus_life_gained(Players::You, 1)),
        Ability::level(2, Cost::mana(mana("{3}{W}"))),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .at_class_level(2)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::level(3, Cost::mana(mana("{4}{W}"))),
        Ability::becomes_class_level::<3>()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Toughness(those()),
                },
            ])),
    ])
    .card();
