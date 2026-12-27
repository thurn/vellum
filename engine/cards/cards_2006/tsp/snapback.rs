// Generated from the card store by `just card header`: notes go below the end marker.
//! Snapback {1}{U}
//! Instant
//!
//! You may exile a blue card from your hand rather than pay this spell's mana cost.
//! Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Snapback
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(1, Zone::Hand, Filter::Colors(Colors::BLUE))],
    }])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
