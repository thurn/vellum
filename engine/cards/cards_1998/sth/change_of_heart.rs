// Generated from the card store by `just card header`: notes go below the end marker.
//! Change of Heart {W}
//! Instant
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Target creature can't attack this turn.
// End of the generated card header.
// Provisional (unread a26b747e9e38, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChangeOfHeart
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Attack {
                    attackers: target(),
                    unless_defender_controls: None,
                },
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card();
