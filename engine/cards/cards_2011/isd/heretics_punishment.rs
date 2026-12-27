// Generated from the card store by `just card header`: notes go below the end marker.
//! Heretic's Punishment {4}{R}
//! Enchantment
//!
//! {3}{R}: Choose any target, then mill three cards. This enchantment deals damage to that
//! permanent or player equal to the greatest mana value among the milled cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HereticsPunishment
    .abilities(&[Ability::activated(Cost::of(mana("{3}{R}"), &[]))
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            mill(you(), 3),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Greatest(Stat::ManaValue, &Objects::Those),
            },
        ]))])
    .card();
