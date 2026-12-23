// Generated from the card store by `just card header`: notes go below the end marker.
//! Formation Breaker {1}{G}
//! Creature — Beast, 2/1
//!
//! Creatures with power less than this creature's power can't block it.
//! As long as you control a creature with a counter on it, this creature gets +1/+2.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FormationBreaker
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::LesserPower)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    creature(),
                    yours(),
                    with_any_counter(),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
    ])
    .card();
