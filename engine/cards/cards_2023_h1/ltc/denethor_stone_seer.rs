// Generated from the card store by `just card header`: notes go below the end marker.
//! Denethor, Stone Seer {1}{U}
//! Legendary Creature — Human Noble, 1/3
//!
//! When Denethor enters, scry 2.
//! {3}{R}, {T}, Sacrifice Denethor: Target player becomes the monarch. Denethor deals 3 damage to
//! any target.
// End of the generated card header.
// Provisional (unread e61b2b26cb26, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DenethorStoneSeer
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::activated(Cost::of(
            mana("{3}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .targeting(&[TargetSpec::player(), TargetSpec::any_target()])
        .effect(&sequence(&[
            become_monarch(target_player()),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Fixed(3),
            },
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
