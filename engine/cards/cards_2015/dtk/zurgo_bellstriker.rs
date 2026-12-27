// Generated from the card store by `just card header`: notes go below the end marker.
//! Zurgo Bellstriker {R}
//! Legendary Creature — Orc Warrior, 2/2
//!
//! Zurgo can't block creatures with power 2 or greater.
//! Dash {1}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZurgoBellstriker
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &Filter::Not(&power_at_least(2)),
            },
            when: When::AsUsual,
        }),
        Ability::dash(),
    ])
    .wordings(&[Wording::of(0).short_name()])
    .casting(&[CastingOption::Dash(mana("{1}{R}"))])
    .card();
