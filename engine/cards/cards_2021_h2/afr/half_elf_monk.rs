// Generated from the card store by `just card header`: notes go below the end marker.
//! Half-Elf Monk {3}{W}
//! Creature — Human Elf Monk, 1/4
//!
//! Vigilance
//! Stunning Strike — {1}{W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 5bc4757203f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HalfElfMonk
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Stunning Strike")])
    .card();
