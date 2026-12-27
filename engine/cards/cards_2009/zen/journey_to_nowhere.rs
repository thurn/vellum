// Generated from the card store by `just card header`: notes go below the end marker.
//! Journey to Nowhere {1}{W}
//! Enchantment
//!
//! When this enchantment enters, exile target creature.
//! When this enchantment leaves the battlefield, return the exiled card to the battlefield under
//! its owner's control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JourneyToNowhere
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_battlefield(exiled_with_this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
