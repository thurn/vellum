// Generated from the card store by `just card header`: notes go below the end marker.
//! Conqueror's Pledge {2}{W}{W}{W}
//! Sorcery
//!
//! Kicker {6} (You may pay an additional {6} as you cast this spell.)
//! Create six 1/1 white Kor Soldier creature tokens. If this spell was kicked, create twelve of
//! those tokens instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Conqueror's Pledge
static KOR_SOLDIER: CardDef = Token::KorSoldierToken.card();

pub static CARD: CardDef = Printed::ConquerorsPledge
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &create_tokens(you(), &KOR_SOLDIER, 12),
        &create_tokens(you(), &KOR_SOLDIER, 6),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Token))])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{6}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&KOR_SOLDIER]);
