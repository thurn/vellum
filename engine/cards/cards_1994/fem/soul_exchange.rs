// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Exchange {B}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, exile a creature you control.
//! Return target creature card from your graveyard to the battlefield. Put a +2/+2 counter on that
//! creature if the exiled creature was a Thrull.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulExchange
    .additional_cost(&[CostPart::exile(
        1,
        Zone::Battlefield,
        creature_you_control(),
    )])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            if_then(
                Condition::Is(
                    Objects::Paid(CostAction::Exile),
                    Filter::Subtype(Subtype::Thrull),
                ),
                &add_counters(those(), CounterKind::PlusTwoPlusTwo, 1),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
