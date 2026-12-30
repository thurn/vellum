// Generated from the card store by `just card header`: notes go below the end marker.
//! Recurring Nightmare {2}{B}
//! Enchantment
//!
//! Sacrifice a creature, Return this enchantment to its owner's hand: Return target creature card
//! from your graveyard to the battlefield. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecurringNightmare
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        CostPart::RETURN_THIS,
    ]))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))
    .effect(&return_to_battlefield(target()))
    .as_a_sorcery()])
    .card();
