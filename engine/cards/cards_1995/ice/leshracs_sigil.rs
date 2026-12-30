// Generated from the card store by `just card header`: notes go below the end marker.
//! Leshrac's Sigil {B}{B}
//! Enchantment
//!
//! Whenever an opponent casts a green spell, you may pay {B}{B}. If you do, look at that player's
//! hand and choose a card from it. The player discards that card.
//! {B}{B}: Return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeshracsSigil
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::EachOpponent,
            Filter::Colors(Colors::GREEN),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{B}{B}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    look_at(you(), hand_of(&that_player())),
                    choose(
                        you(),
                        cards_in(Zone::Hand, &that_player(), Filter::Any),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Graveyard, Place::None),
                    ),
                    discard_cards(those()),
                ]),
            ),
        ])),
        Ability::activated(Cost::mana(mana("{B}{B}"))).effect(&return_to_hand(this())),
    ])
    .card();
