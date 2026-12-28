// Generated from the card store by `just card header`: notes go below the end marker.
//! Betrayal of Flesh {5}{B}
//! Instant
//!
//! Choose one —
//! • Destroy target creature.
//! • Return target creature card from your graveyard to the battlefield.
//! Entwine—Sacrifice three lands. (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BetrayalOfFlesh
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&destroy(target()), &[TargetSpec::creature()]),
        Mode::new(
            &return_to_battlefield(target()),
            &[TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
            ]))],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice_n(land(), 3)],
    }])
    .card();
