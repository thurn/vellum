// Generated from the card store by `just card header`: notes go below the end marker.
//! Ensnared by the Mara {2}{R}{R}
//! Sorcery
//!
//! Each opponent faces a villainous choice — They exile cards from the top of their library until
//! they exile a nonland card, then you may cast that card without paying its mana cost, or that
//! player exiles the top four cards of their library and Ensnared by the Mara deals damage equal to
//! the total mana value of those exiled cards to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::EnsnaredByTheMara
    .abilities(&[Ability::spell().effect(&for_each_player(
        each_opponent(),
        &villainous_choice(
            that_player(),
            &[
                Effect::ExileUntil {
                    player: that_player(),
                    matching: ExileMatch::Card {
                        filter: nonland(),
                        below: None,
                    },
                    when_found: &may_cast_free(you(), those()),
                },
                sequence(&[
                    exile(Objects::LibraryTop {
                        players: &Players::ThatPlayer,
                        count: &Amount::Fixed(4),
                    }),
                    Effect::DealDamage {
                        to: Recipients::Players(Players::ThatPlayer),
                        amount: Amount::ManaValue(those()),
                    },
                ]),
            ],
        ),
    ))])
    .card();
