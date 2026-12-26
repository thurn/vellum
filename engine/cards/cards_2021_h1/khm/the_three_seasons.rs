// Generated from the card store by `just card header`: notes go below the end marker.
//! The Three Seasons {G}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Mill three cards.
//! II — Return up to two target snow permanent cards from your graveyard to your hand.
//! III — Choose three cards in each graveyard. Their owners shuffle those cards into their
//! libraries.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheThreeSeasons
    .abilities(&[
        Ability::chapter(1).effect(&mill(you(), 3)),
        Ability::chapter(2)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::SNOW),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::chapter(3).effect(&for_each_player(
            Players::EachPlayer,
            &sequence(&[
                choose_cards_among(
                    you(),
                    cards_in(Zone::Graveyard, &Players::ThatPlayer, Filter::Any),
                    3,
                ),
                shuffle_into(Players::ThatPlayer, those()),
            ]),
        )),
    ])
    .card();
