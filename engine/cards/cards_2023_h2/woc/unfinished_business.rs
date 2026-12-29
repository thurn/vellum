// Generated from the card store by `just card header`: notes go below the end marker.
//! Unfinished Business {3}{W}{W}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield, then return up to two target
//! Aura and/or Equipment cards from your graveyard to the battlefield attached to that creature.
//! (If the Auras can't enchant that creature, they remain in your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnfinishedBusiness
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), yours()]),
            ),
            TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Aura),
                        Filter::Subtype(Subtype::Equipment),
                    ]),
                    yours(),
                ]),
            ),
        ])
        .effect(&sequence(&[
            return_to_battlefield(nth_target(0)),
            put_onto_attached(
                &onto_battlefield(nth_target(1)),
                &Filter::OneOf(&Objects::Those),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
