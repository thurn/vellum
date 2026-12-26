// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mending of Dominaria {3}{G}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Mill two cards, then you may return a creature card from your graveyard to your hand.
//! III — Return all land cards from your graveyard to the battlefield, then shuffle your graveyard
//! into your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMendingOfDominaria
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&sequence(&[
            mill(you(), 2),
            may_choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::chapter(3).effect(&sequence(&[
            put_onto_battlefield(&onto_battlefield(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::Types(Types::LAND),
            ))),
            shuffle_into(you(), graveyard_of(&Players::You)),
        ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Then]),
        Wording::of(1).joined(&[Join::Then]),
    ])
    .card();
