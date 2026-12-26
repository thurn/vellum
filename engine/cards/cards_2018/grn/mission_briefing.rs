// Generated from the card store by `just card header`: notes go below the end marker.
//! Mission Briefing {U}{U}
//! Instant
//!
//! Surveil 2, then choose an instant or sorcery card in your graveyard. You may cast it this turn.
//! If that spell would be put into your graveyard, exile it instead. (To surveil 2, look at the top
//! two cards of your library, then put any number of them into your graveyard and the rest on top
//! of your library in any order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::MissionBriefing
    .abilities(&[Ability::spell().effect(&sequence(&[
        surveil(you(), 2),
        choose_cards_among(
            you(),
            cards_in(Zone::Graveyard, &Players::You, instant_or_sorcery()),
            1,
        ),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.exiled_instead().worded_this_turn(),
        ),
    ]))])
    .card();
