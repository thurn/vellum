// Generated from the card store by `just card header`: notes go below the end marker.
//! The Fall of Lord Konda {2}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Exile target creature an opponent controls with mana value 4 or greater.
//! II — Each player gains control of all permanents they own.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Fragment of Konda
//! Enchantment Creature — Human Noble, 1/3
//!
//! Defender
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TheFallOfLordKonda,
    PrintedShape::TheFallOfLordKonda,
    &[
        Printed::TheFallOfLordKonda.abilities(&[
            Ability::chapter(1)
                .target(&TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::stat(Stat::ManaValue, Comparison::AtLeast, StatValue::Number(4)),
                ])))
                .effect(&exile(target())),
            Ability::chapter(2).effect(&for_each_object(
                permanents(Filter::Any),
                &modify(
                    Objects::Each,
                    &[Modification::ControlBy(&Players::OwnerOf(Objects::Each))],
                    Duration::Indefinite,
                ),
            )),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::FragmentOfKonda
            .keywords(Keywords::DEFENDER)
            .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))]),
    ],
);
