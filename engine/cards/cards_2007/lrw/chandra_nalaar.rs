// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra Nalaar {3}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 6
//!
//! +1: Chandra Nalaar deals 1 damage to target player or planeswalker.
//! −X: Chandra Nalaar deals X damage to target creature.
//! −8: Chandra Nalaar deals 10 damage to target player or planeswalker and each creature that
//! player or that planeswalker's controller controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const PLAYER_OR_WALKER: TargetSpec = TargetSpec::one(
    TargetKind::PermanentOrPlayer,
    Filter::Types(Types::PLANESWALKER),
);

pub static CARD: CardDef = Printed::ChandraNalaar
    .abilities(&[
        Ability::loyalty(1)
            .target(&PLAYER_OR_WALKER)
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::loyalty_x())
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            }),
        Ability::loyalty(-8)
            .target(&PLAYER_OR_WALKER)
            .effect(&Effect::DealDamage {
                to: target_and_their_creatures(SpecIx::new(0)),
                amount: Amount::Fixed(10),
            }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::Name)]),
        Wording::of(1).refers(&[(0, Reference::Name)]),
        Wording::of(2).refers(&[(0, Reference::Name)]),
    ])
    .card();
