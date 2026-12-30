// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of the Enigma {4}{U}
//! Sorcery
//!
//! Target player draws four cards.
//! Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If
//! planeswalk gets more votes, planeswalk. If chaos gets more votes or the vote is tied, chaos
//! ensues.
// End of the generated card header.

use crate::prelude::*;

/// "Planeswalk" moves no card: no format has a planar deck.
const WILL: Effect = Effect::vote(
    &["planeswalk", "chaos"],
    &if_else(
        Condition::Compare(Amount::Votes(0), Comparison::MoreThan, Amount::Votes(1)),
        &Effect::Keyword(&KeywordEffect::MayPlaneswalk(Players::You)),
        &Effect::Keyword(&KeywordEffect::ChaosEnsues),
    ),
);

pub static CARD: CardDef = Printed::PathOfTheEnigma
    .abilities(&[Ability::spell().target(&TargetSpec::player()).effect(&sequence(&[
        draw(target_player(), 4),
        WILL,
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Will of the Planeswalkers")])
    .card();
