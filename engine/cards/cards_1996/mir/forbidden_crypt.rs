// Generated from the card store by `just card header`: notes go below the end marker.
//! Forbidden Crypt {3}{B}{B}
//! Enchantment
//!
//! If you would draw a card, return a card from your graveyard to your hand instead. If you can't,
//! you lose the game.
//! If a card would be put into your graveyard from anywhere, exile that card instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A card would be put into your graveyard": a token is not a card, so it still goes there.
static YOUR_CARDS: Filter =
    Filter::All(&[Filter::Owned(&Players::You), Filter::Not(&Filter::Token)]);

pub static CARD: CardDef = Printed::ForbiddenCrypt
    .abilities(&[
        Ability::replacing(&Replacement::draws(Players::You)).effect(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Graveyard, &Players::You, Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
            if_then(Condition::Not(&Condition::Did), &lose_game(you())),
        ])),
        Ability::replacing(&Replacement::put_into(
            &YOUR_CARDS,
            Zone::Graveyard,
            Zone::Exile,
        )),
    ])
    .card();
