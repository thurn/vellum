// Generated from the card store by `just card header`: notes go below the end marker.
//! Simon, Wild Magic Sorcerer {2}{U}
//! Legendary Creature — Human Elf Shaman Sorcerer, 1/1
//!
//! Whenever you cast an instant or sorcery spell with mana value 3 or greater, roll a d20.
//! 1-9 | Each player draws a card.
//! 10-19 | You draw a card.
//! 20 | Copy that spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BIG_SPELL: Filter = Filter::All(&[
    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
    mana_value_at_least(3),
]);

pub static CARD: CardDef = Printed::SimonWildMagicSorcerer
    .abilities(&[
        Ability::triggered(&const { Trigger::casts(Players::You, BIG_SPELL) }).effect(
            &Effect::roll_d(
                20,
                &[
                    row(1, 9, &[draw(Players::EachPlayer, 1)]),
                    row(10, 19, &[draw(you(), 1)]),
                    row(20, 20, &[copy_spell(Objects::TriggeredOn)]),
                ],
            ),
        ),
    ])
    .card();
