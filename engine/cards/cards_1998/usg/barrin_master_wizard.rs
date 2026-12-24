// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrin, Master Wizard {1}{U}{U}
//! Legendary Creature — Human Wizard, 1/1
//!
//! {2}, Sacrifice a permanent: Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 3a1046efa27e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrinMasterWizard
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::sacrifice(Filter::Any)]))
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target())),
    ])
    .card();
