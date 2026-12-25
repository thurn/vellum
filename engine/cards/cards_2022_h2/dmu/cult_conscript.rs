// Generated from the card store by `just card header`: notes go below the end marker.
//! Cult Conscript {B}
//! Creature — Skeleton Warrior, 2/1
//!
//! This creature enters tapped.
//! {1}{B}: Return this card from your graveyard to the battlefield. Activate only if a non-Skeleton
//! creature died under your control this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NON_SKELETON_CREATURE: Filter =
    Filter::All(&[creature(), Filter::Not(&Filter::Subtype(Subtype::Skeleton))]);

pub static CARD: CardDef = Printed::CultConscript
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::mana(mana("{1}{B}")))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::ZoneMoves(ZoneMoves::died(&NON_SKELETON_CREATURE)),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .in_graveyard()
            .effect(&return_to_battlefield(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
