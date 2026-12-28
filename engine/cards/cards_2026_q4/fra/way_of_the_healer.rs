// Generated from the card store by `just card header`: notes go below the end marker.
//! Way of the Healer {3}{W}
//! Legendary Enchantment
//!
//! When Way of the Healer enters, empower Jace 5. (Put five loyalty counters on a Jace token you
//! control. If you don't control one, first create a blue Jace planeswalker token with "[−1]:
//! Surveil 1" and "[−3]: Draw a card.")
//! Planeswalkers you control have "[−2]: Create a 2/2 colorless Wizard Soldier creature token named
//! Cadet. Surveil 1."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CADET: CardDef = Token::Cadet.card();

pub static CARD: CardDef = Printed::WayOfTheHealer
    .abilities(&[
        when_enters(&empower_jace(Amount::Fixed(5))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::loyalty(-2)).effect(&sequence(&[
        create_tokens(you(), &CADET, 1),
        surveil(you(), 1),
    ]))])
    .card()
    .creating(&[&JACE_TOKEN, &CADET]);
