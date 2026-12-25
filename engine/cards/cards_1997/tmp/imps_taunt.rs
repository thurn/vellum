// Generated from the card store by `just card header`: notes go below the end marker.
//! Imps' Taunt {1}{B}
//! Instant
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Target creature attacks this turn if able.
// End of the generated card header.
// Provisional (unread c488a51a4a9f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpsTaunt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::MustAttack(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card();
