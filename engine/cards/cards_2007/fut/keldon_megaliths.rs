// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Megaliths
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
//! Hellbent — {1}{R}, {T}: This land deals 1 damage to any target. Activate only if you have no
//! cards in hand.
// End of the generated card header.
// Provisional (unread 257eafc28154, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonMegaliths
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .flavor_words(&[FlavorWord::new(2, "Hellbent")])
    .card();
