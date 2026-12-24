// Generated from the card store by `just card header`: notes go below the end marker.
//! Memorial to Folly
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! {2}{B}, {T}, Sacrifice this land: Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread d88aef8f7a6d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemorialToFolly
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target())),
    ])
    .card();
