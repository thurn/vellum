// Generated from the card store by `just card header`: notes go below the end marker.
//! Aboroth {4}{G}{G}
//! Creature — Elemental, 9/9
//!
//! Cumulative upkeep—Put a -1/-1 counter on this creature. (At the beginning of your upkeep, put an
//! age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age
//! counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PUT_COUNTER: Effect = add_counters(this(), CounterKind::MinusOne, 1);
static UPKEEP: Effect = Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
    each: &PUT_COUNTER,
    limit: UpkeepLimit::AnyOf(Objects::This),
}));

pub static CARD: CardDef = Printed::Aboroth
    .abilities(&[Ability::cumulative_upkeep_action(&UPKEEP)])
    .card();
