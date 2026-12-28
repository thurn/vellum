// Generated from the card store by `just card header`: notes go below the end marker.
//! Way of the Wildspeaker {4}{G}
//! Legendary Enchantment
//!
//! When Way of the Wildspeaker enters, empower Jace 7. (Put seven loyalty counters on a Jace token
//! you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]:
//! Surveil 1" and "[−3]: Draw a card.")
//! Planeswalkers you control have "[−4]: Create a 4/4 green Beast creature token with trample."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEAST: CardDef = Token::BeastToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::WayOfTheWildspeaker
    .abilities(&[
        when_enters(&empower_jace(Amount::Fixed(7))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::loyalty(-4)).effect(&create_tokens(you(), &BEAST, 1))])
    .card()
    .creating(&[&JACE_TOKEN, &BEAST]);
