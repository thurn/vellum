// Generated from the card store by `just card header`: notes go below the end marker.
//! Kenessos, Priest of Thassa {1}{U}
//! Legendary Creature — Merfolk Cleric, 1/3
//!
//! If you would scry a number of cards, scry that many cards plus one instead.
//! {3}{G/U}: Look at the top card of your library. If it's a Kraken, Leviathan, Octopus, or Serpent
//! creature card, you may put it onto the battlefield. If you don't put the card onto the
//! battlefield, you may put it on the bottom of your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SEA_MONSTER: Filter = Filter::All(&[
    creature(),
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Kraken),
        Filter::Subtype(Subtype::Leviathan),
        Filter::Subtype(Subtype::Octopus),
        Filter::Subtype(Subtype::Serpent),
    ]),
]);

pub static CARD: CardDef = Printed::KenessosPriestOfThassa
    .abilities(&[
        Ability::replacing(&Replacement::scries_plus(Players::You, 1)),
        Ability::activated(Cost::mana(mana("{3}{G/U}"))).effect(&sequence(&[
            look_at(you(), top_of_library(&Players::You, 1)),
            may_choose(
                you(),
                Objects::Matching(&Objects::Those, SEA_MONSTER),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
            if_then(
                Condition::Not(&Condition::Did),
                &may(
                    you(),
                    // Not the top card, which is another one if the card was exiled instead.
                    &put_into_library(Objects::LookedAt, LibraryPosition::Bottom),
                ),
            ),
        ])),
    ])
    .card();
