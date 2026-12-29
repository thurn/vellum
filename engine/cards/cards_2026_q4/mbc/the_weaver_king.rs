// Generated from the card store by `just card header`: notes go below the end marker.
//! The Weaver King {4}{U}{B}
//! Legendary Creature — Horror Wizard, 3/6
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Whenever The Weaver King deals combat damage to a player, they mill that many cards. Then for
//! each opponent, put a creature card from that player's graveyard that was put there from their
//! library this turn onto the battlefield under your control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWeaverKing
    .keywords(Keywords::SHADOW)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Mill {
                player: that_player(),
                count: Amount::Carried,
            },
            for_each_player(
                Players::EachOpponent,
                &sequence(&[
                    choose_cards_among(
                        you(),
                        cards_in(
                            Zone::Graveyard,
                            &that_player(),
                            Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::PutIntoGraveyardThisTurn {
                                    from: Some(Zone::Library),
                                },
                            ]),
                        ),
                        1,
                    ),
                    put_onto_battlefield(&onto_battlefield_under(those(), you())),
                ]),
            ),
        ])),
    ])
    .card();
