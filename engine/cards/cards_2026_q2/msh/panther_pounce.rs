// Generated from the card store by `just card header`: notes go below the end marker.
//! Panther Pounce {W}
//! Instant
//!
//! Target player investigates. Target creature gets +1/+0 and gains flying until end of turn. Untap
//! it. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw
//! a card.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

static TARGET_PLAYER_INVESTIGATES: KeywordEffect = KeywordEffect::Investigate {
    player: target_player(),
    count: 1,
    token: &CLUE,
};

pub static CARD: CardDef = Printed::PantherPounce
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::player(), TargetSpec::creature()])
        .effect(&sequence(&[
            Effect::Keyword(&TARGET_PLAYER_INVESTIGATES),
            modify(
                nth_target(1),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Untap(nth_target(1)),
        ]))])
    .card()
    .creating(&[&CLUE]);
