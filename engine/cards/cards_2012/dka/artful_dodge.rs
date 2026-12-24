// Generated from the card store by `just card header`: notes go below the end marker.
//! Artful Dodge {U}
//! Sorcery
//!
//! Target creature can't be blocked this turn.
//! Flashback {U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 90ea8cee38a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtfulDodge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{U}"),
        parts: &[],
    }])
    .card();
