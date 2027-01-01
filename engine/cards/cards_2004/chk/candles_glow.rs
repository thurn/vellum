// Generated from the card store by `just card header`: notes go below the end marker.
//! Candles' Glow {1}{W}
//! Instant — Arcane
//!
//! Prevent the next 3 damage that would be dealt to any target this turn. You gain life equal to
//! the damage prevented this way.
//! Splice onto Arcane {1}{W} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::CandlesGlow
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&Effect::Damage(DamageInstruction::PreventDamage {
                to: Recipients::target(SpecIx::new(0)),
                prevention: Prevention::NextAndGainLife(3),
                from: None,
                side: PreventSide::To,
                combat_only: false,
                then: None,
            })),
        Ability::splice_onto(&ARCANE, mana("{1}{W}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
