// Generated from the card store by `just card header`: notes go below the end marker.
//! Together as One {6}
//! Sorcery
//!
//! Converge — Target player draws X cards, Together as One deals X damage to any target, and you
//! gain X life, where X is the number of colors of mana spent to cast this spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::TogetherAsOne
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::player(), TargetSpec::any_target()])
        .where_x()
        .effect(&sequence(&[
            Effect::Draw {
                player: target_player(),
                count: Amount::Paid(PaidAmount::ColorsSpent),
            },
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Paid(PaidAmount::ColorsSpent),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Paid(PaidAmount::ColorsSpent),
            },
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
