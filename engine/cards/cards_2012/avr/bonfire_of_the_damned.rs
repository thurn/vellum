// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonfire of the Damned {X}{X}{R}
//! Sorcery
//!
//! Bonfire of the Damned deals X damage to target player or planeswalker and each creature that
//! player or that planeswalker's controller controls.
//! Miracle {X}{R} (You may cast this card for its miracle cost when you draw it if it's the first
//! card you drew this turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BonfireOfTheDamned
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&Effect::DealDamage {
                to: target_and_their_creatures(SpecIx::new(0)),
                amount: Amount::X,
            }),
        Ability::miracle(),
    ])
    .casting(&[CastingOption::Miracle(mana("{X}{R}"))])
    .card();
