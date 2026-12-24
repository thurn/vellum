// Generated from the card store by `just card header`: notes go below the end marker.
//! Strands of Night {2}{B}{B}
//! Enchantment
//!
//! {B}{B}, Pay 2 life, Sacrifice a Swamp: Return target creature card from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (unread 03ee3b3cb0f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrandsOfNight
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}{B}"),
        &[
            CostPart::Life(2),
            CostPart::sacrifice(Filter::Subtype(Subtype::Swamp)),
        ],
    ))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))
    .effect(&return_to_battlefield(target()))])
    .card();
