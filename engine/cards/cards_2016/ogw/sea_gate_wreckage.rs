// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Gate Wreckage
//! Land
//!
//! {T}: Add {C}. ({C} represents colorless mana.)
//! {2}{C}, {T}: Draw a card. Activate only if you have no cards in hand.
// End of the generated card header.
// Provisional (unread 4b86e1c79ddc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaGateWreckage
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}{C}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
