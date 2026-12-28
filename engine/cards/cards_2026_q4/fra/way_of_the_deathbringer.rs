// Generated from the card store by `just card header`: notes go below the end marker.
//! Way of the Deathbringer {2}{B}
//! Legendary Enchantment
//!
//! When Way of the Deathbringer enters, empower Jace 5. (Put five loyalty counters on a Jace token
//! you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]:
//! Surveil 1" and "[−3]: Draw a card.")
//! Planeswalkers you control have "[−2]: You may sacrifice a creature. If you do, create a 4/4
//! green Beast creature token with trample."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEAST: CardDef = Token::BeastToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::WayOfTheDeathbringer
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
        may(
            you(),
            &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
        ),
        if_then(Condition::Did, &create_tokens(you(), &BEAST, 1)),
    ]))])
    .card()
    .creating(&[&JACE_TOKEN, &BEAST]);
