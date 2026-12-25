// Generated from the card store by `just card header`: notes go below the end marker.
//! Brion Stoutarm {2}{R}{W}
//! Legendary Creature — Giant Warrior, 4/4
//!
//! Lifelink
//! {R}, {T}, Sacrifice another creature: Brion Stoutarm deals damage equal to the sacrificed
//! creature's power to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 1e8f36c87707, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BrionStoutarm
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
        ],
    ))
    .target(&TargetSpec::one(
        TargetKind::PermanentOrPlayer,
        Filter::Types(Types::PLANESWALKER),
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
    })])
    .card();
