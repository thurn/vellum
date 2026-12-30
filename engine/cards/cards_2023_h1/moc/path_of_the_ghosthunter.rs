// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of the Ghosthunter {X}{1}{W}
//! Sorcery
//!
//! Create X 1/1 white Spirit creature tokens with flying.
//! Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If
//! planeswalk gets more votes, planeswalk. If chaos gets more votes or the vote is tied, chaos
//! ensues.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Path of the Ghosthunter
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

/// "Planeswalk" moves no card: no format has a planar deck.
const WILL: Effect = Effect::vote(
    &["planeswalk", "chaos"],
    &if_else(
        Condition::Compare(Amount::Votes(0), Comparison::MoreThan, Amount::Votes(1)),
        &Effect::Keyword(&KeywordEffect::MayPlaneswalk(Players::You)),
        &Effect::Keyword(&KeywordEffect::ChaosEnsues),
    ),
);

pub static CARD: CardDef = Printed::PathOfTheGhosthunter
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(you(), &SPIRIT, Amount::X, Arrival::NONE),
        WILL,
    ]))])
    .card()
    .creating(&[&SPIRIT]);
