// Generated from the card store by `just card header`: notes go below the end marker.
//! Warbringer {3}{R}
//! Creature — Orc Berserker, 3/3
//!
//! Dash costs you pay cost {2} less (as long as this creature is on the battlefield).
//! Dash {2}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Warbringer
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessForKind(CastingKind::Dash, 2),
        )),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{2}{R}"))])
    .card();
