// Generated from the card store by `just card header`: notes go below the end marker.
//! Way of the Pyromancer {1}{R}
//! Legendary Enchantment
//!
//! When Way of the Pyromancer enters, empower Jace 2. (Put two loyalty counters on a Jace token you
//! control. If you don't control one, first create a blue Jace planeswalker token with "[−1]:
//! Surveil 1" and "[−3]: Draw a card.")
//! Planeswalkers you control have "[+1]: Add {R}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WayOfThePyromancer
    .abilities(&[
        when_enters(&empower_jace(Amount::Fixed(2))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::loyalty(1)).effect(&add_mana_of_kind(
            you(),
            ManaColor::Red,
            Amount::Fixed(1),
        )),
    ])
    .card()
    .creating(&[&JACE_TOKEN]);
