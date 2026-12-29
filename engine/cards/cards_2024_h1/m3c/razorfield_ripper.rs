// Generated from the card store by `just card header`: notes go below the end marker.
//! Razorfield Ripper {2}{W}
//! Artifact Creature — Equipment Rhino, 3/3
//!
//! Whenever this creature or equipped creature attacks, you get {E} (an energy counter), then it
//! gets +X/+X until end of turn, where X is the amount of {E} you have.
//! Reconfigure—Pay {2} or {E}{E}{E}. (Pay {2} or {E}{E}{E}: Attach to target creature you control;
//! or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a
//! creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// The energy you have, the X of its bonus.
static ENERGY: Amount = Amount::PlayerCounters(Players::You, CounterKind::Energy);

/// "Reconfigure—Pay {2} or {E}{E}{E}".
const RECONFIGURE: Cost = Cost::of_parts(&[CostPart::OneOf(&[
    Cost::mana(mana("{2}")),
    Cost::of_parts(&[CostPart::PayCounters(CounterKind::Energy, 3)]),
])]);

pub static CARD: CardDef = Printed::RazorfieldRipper
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            Subject::ThisOr(Filter::OneOf(&Objects::AttachedTo)),
        ))
        .effect(&sequence(&[
            add_player_counters(you(), CounterKind::Energy, 1),
            modify(
                Objects::TriggeredOn,
                &[Modification::plus_pt_by(&ENERGY, &ENERGY)],
                Duration::EndOfTurn,
            ),
        ]))
        .where_x(),
        Ability::reconfigure_attach_cost(RECONFIGURE),
        Ability::reconfigure_unattach_cost(RECONFIGURE),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
