// Generated from the card store by `just card header`: notes go below the end marker.
//! Foreboding Steamboat {3}{B}{B}
//! Artifact — Vehicle, 5/7
//!
//! When this Vehicle enters, each player chooses two nontoken, non-Vehicle creatures they control.
//! Exile them until this Vehicle leaves the battlefield.
//! Whenever this Vehicle attacks, put a card exiled with it into its owner's graveyard. If you do,
//! investigate.
//! Crew 2
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::ForebodingSteamboat
    .abilities(&[
        when_enters(&sequence(&[
            for_each_player(
                each_player(),
                &choose_cards_among(
                    that_player(),
                    permanents_controlled_by(
                        &that_player(),
                        Filter::All(&[
                            creature(),
                            nontoken(),
                            Filter::Not(&Filter::Subtype(Subtype::Vehicle)),
                        ]),
                    ),
                    2,
                ),
            ),
            exile_until_this_leaves(those()),
        ])),
        whenever_attacks(&sequence(&[
            choose(
                you(),
                exiled_with_this(),
                Prompt::new(Purpose::Choose).most(1),
            ),
            put_into_graveyard(those()),
            if_then(if_you_do(), &investigate()),
        ])),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
