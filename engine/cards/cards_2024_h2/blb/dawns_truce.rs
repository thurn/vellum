// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawn's Truce {1}{W}
//! Instant
//!
//! Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a
//! card before its other effects.)
//! You and permanents you control gain hexproof until end of turn. If the gift was promised,
//! permanents you control also gain indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::GIFT_A_CARD;

pub static CARD: CardDef = Printed::DawnsTruce
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::gift_promised(&GIFT_A_CARD),
        change_rule(
            &RuleChange {
                players: you(),
                what: Governed::Player(PlayerRules::HEXPROOF),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::Whose(&you())),
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Paid(CastingKind::Gift),
            &modify(
                permanents(Filter::Whose(&you())),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .casting(&[CastingOption::Gift])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
