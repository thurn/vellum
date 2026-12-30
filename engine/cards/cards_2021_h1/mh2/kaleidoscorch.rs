// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaleidoscorch {1}{R}
//! Sorcery
//!
//! Converge — Kaleidoscorch deals X damage to any target, where X is the number of colors of mana
//! spent to cast this spell.
//! Flashback {4}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 220cd6e75e1c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Kaleidoscorch
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Paid(PaidAmount::ColorsSpent),
        })])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{R}"),
        parts: &[],
    }])
    .card();
