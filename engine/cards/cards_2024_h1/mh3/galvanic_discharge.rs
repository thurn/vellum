// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanic Discharge {R}
//! Instant
//!
//! Choose target creature or planeswalker. You get {E}{E}{E} (three energy counters), then you may
//! pay any amount of {E}. Galvanic Discharge deals that much damage to that permanent.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::{Recipients, SpecIx};

pub static CARD: CardDef = Printed::GalvanicDischarge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE.union(Types::PLANESWALKER),
        )))
        .effect(&sequence(&[
            add_player_counters(you(), CounterKind::Energy, 3),
            may_pay_any_counters(Players::You, CounterKind::Energy),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ThatMany,
            },
        ]))])
    .card();
