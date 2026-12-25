// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien on the Hunt {4}{G}{G}
//! Legendary Planeswalker — Vivien, loyalty 4
//!
//! +2: You may sacrifice a creature. If you do, search your library for a creature card with mana
//! value equal to 1 plus the sacrificed creature's mana value, put it onto the battlefield, then
//! shuffle.
//! +1: Mill five cards, then put any number of creature cards milled this way into your hand.
//! −1: Create a 4/4 green Rhino Warrior creature token.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vivien on the Hunt
static RHINO_WARRIOR: CardDef = Token::RhinoWarriorToken.card();

pub static CARD: CardDef = Printed::VivienOnTheHunt
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
            ),
            if_then(
                if_you_do(),
                &search(
                    you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::stat(
                            Stat::ManaValue,
                            Comparison::Equal,
                            StatValue::Amount(&Amount::Plus(
                                1,
                                &Amount::ManaValue(Objects::Sacrificed),
                            )),
                        ),
                    ]),
                    Found::OntoBattlefield,
                ),
            ),
        ])),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            mill(you(), 5),
            choose_any_number(
                you(),
                matching(&Objects::Milled, creature()),
                Prompt::new(Purpose::Choose),
            ),
            return_to_hand(those()),
        ])),
        Ability::activated(Cost::loyalty(-1)).effect(&create_tokens(you(), &RHINO_WARRIOR, 1)),
    ])
    .card()
    .creating(&[&RHINO_WARRIOR]);
