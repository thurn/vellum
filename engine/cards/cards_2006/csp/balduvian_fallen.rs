// Generated from the card store by `just card header`: notes go below the end marker.
//! Balduvian Fallen {3}{B}
//! Creature — Zombie, 3/5
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Whenever this creature's cumulative upkeep is paid, it gets +1/+0 until end of turn for each {B}
//! or {R} spent this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PAID: Trigger = Trigger::of(
    TriggerEvent::CumulativeUpkeepPaid,
    vellum_card::Subject::This,
);
static PUMP: Effect = modify(
    this(),
    &[Modification::plus_pt_by(
        &Amount::Paid(PaidAmount::UpkeepManaSpent(
            Colors::BLACK.union(Colors::RED),
        )),
        &Amount::Fixed(0),
    )],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::BalduvianFallen
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::triggered(&PAID).effect(&PUMP),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
