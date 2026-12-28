// Generated from the card store by `just card header`: notes go below the end marker.
//! Flaring Pain {1}{R}
//! Instant
//!
//! Damage can't be prevented this turn.
//! Flashback {R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NO_PREVENTION: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::PreventDamage { combat_only: false },
    when: When::Never,
};

pub static CARD: CardDef = Printed::FlaringPain
    .abilities(&[Ability::spell().effect(&change_rule(&NO_PREVENTION, Duration::EndOfTurn))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{R}"),
        parts: &[],
    }])
    .card();
