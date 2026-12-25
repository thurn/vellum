// Generated from the card store by `just card header`: notes go below the end marker.
//! Burdened Stoneback {1}{W}
//! Creature — Giant Warrior, 4/4
//!
//! This creature enters with two -1/-1 counters on it.
//! {1}{W}, Remove a counter from this creature: Target creature gains indestructible until end of
//! turn. Activate only as a sorcery. (Damage and effects that say "destroy" don't destroy it. If
//! its toughness is 0 or less, it still dies.)
// End of the generated card header.
// Provisional (unread 86ab82294a47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurdenedStoneback
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::remove_any()]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
