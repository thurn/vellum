// Generated from the card store by `just card header`: notes go below the end marker.
//! Ardent Dustspeaker {4}{R}
//! Creature — Minotaur Shaman, 3/4
//!
//! Whenever this creature attacks, you may put an instant or sorcery card from your graveyard on
//! the bottom of your library. If you do, exile the top two cards of your library. You may play
//! those cards this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArdentDustspeaker
    .abilities(&[whenever_attacks(&sequence(&[
        may_choose(
            you(),
            cards_in(Zone::Graveyard, &Players::You, instant_or_sorcery()),
            Prompt::new(Purpose::Choose).most(1),
        ),
        put_into_library(those(), LibraryPosition::Bottom),
        if_then(
            if_you_do(),
            &sequence(&[
                exile(top_of_library(&you(), 2)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ]),
        ),
    ]))])
    .card();
