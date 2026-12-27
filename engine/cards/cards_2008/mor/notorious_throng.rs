// Generated from the card store by `just card header`: notes go below the end marker.
//! Notorious Throng {3}{U}
//! Kindred Sorcery — Rogue
//!
//! Prowl {5}{U} (You may cast this for its prowl cost if you dealt combat damage to a player this
//! turn with a Rogue.)
//! Create X 1/1 black Faerie Rogue creature tokens with flying, where X is the damage dealt to your
//! opponents this turn. If this spell's prowl cost was paid, take an extra turn after this one.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CostKeyword;

static FAERIE_ROGUE: CardDef = Token::FaerieRogueTokenB.keywords(Keywords::FLYING).card();
pub static CARD: CardDef = Printed::NotoriousThrong
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(
            you(),
            &FAERIE_ROGUE,
            Amount::Tally(Players::EachOpponent, Tally::DamageTaken, Span::ThisTurn),
            Arrival::NONE,
        ),
        if_then(Condition::Paid(CastingKind::Prowl), &extra_turn(you())),
    ]))])
    .casting(&[CastingOption::keyed(CostKeyword::Prowl, mana("{5}{U}"))])
    .card()
    .creating(&[&FAERIE_ROGUE]);
