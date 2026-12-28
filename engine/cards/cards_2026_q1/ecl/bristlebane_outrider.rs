// Generated from the card store by `just card header`: notes go below the end marker.
//! Bristlebane Outrider {3}{G}
//! Creature — Kithkin Knight, 3/5
//!
//! This creature can't be blocked by creatures with power 2 or less.
//! As long as another creature entered the battlefield under your control this turn, this creature
//! gets +2/+0.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_CREATURE: Filter = creature();

pub static CARD: CardDef = Printed::BristlebaneOutrider
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::EnteredThisTurnUnder {
                players: Players::You,
                filter: &A_CREATURE,
                another: true,
            }),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
    ])
    .card();
