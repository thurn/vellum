// Generated from the card store by `just card header`: notes go below the end marker.
//! Discontinuity {3}{U}{U}{U}
//! Instant
//!
//! During your turn, this spell costs {2}{U}{U} less to cast.
//! End the turn. (Exile all spells and abilities from the stack, including this card. The player
//! whose turn it is discards down to their maximum hand size. Damage wears off, and "this turn" and
//! "until end of turn" effects end.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::Discontinuity
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessMana(&mana("{2}{U}{U}")),
        ))
        .on_the_stack()
        .only_if(&Condition::TurnOf(Players::You)),
        Ability::spell().effect(&end_turn()),
    ])
    .card();
