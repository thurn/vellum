// Generated from the card store by `just card header`: notes go below the end marker.
//! Xenagos, the Reveler {2}{R}{G}
//! Legendary Planeswalker — Xenagos, loyalty 3
//!
//! +1: Add X mana in any combination of {R} and/or {G}, where X is the number of creatures you
//! control.
//! 0: Create a 2/2 red and green Satyr creature token with haste.
//! −6: Exile the top seven cards of your library. You may put any number of creature and/or land
//! cards from among them onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Xenagos, the Reveler
static SATYR: CardDef = Token::SatyrToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::XenagosTheReveler
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .where_x()
            .effect(&Effect::AddManaInAnyCombination {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                colors: Colors::RED.union(Colors::GREEN),
            }),
        Ability::activated(Cost::loyalty(0)).effect(&create_tokens(you(), &SATYR, 1)),
        Ability::activated(Cost::loyalty(-6)).effect(&sequence(&[
            exile(top_of_library(&you(), 7)),
            Effect::ChooseCards {
                player: you(),
                among: matching(
                    &Objects::ExiledThisWay,
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::LAND),
                    ]),
                ),
                count: Amount::Fixed(7),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose),
            },
            return_to_battlefield(those()),
        ])),
    ])
    .card()
    .creating(&[&SATYR]);
