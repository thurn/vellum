// Generated from the card store by `just card header`: notes go below the end marker.
//! Expansion {U/R}{U/R}
//! Instant
//!
//! Copy target instant or sorcery spell with mana value 4 or less. You may choose new targets for
//! the copy.
//!
//! Explosion {X}{U}{U}{R}{R}
//! Instant
//!
//! Explosion deals X damage to any target. Target player draws X cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = card_with_shape(
    Card::ExpansionExplosion,
    PrintedShape::Expansion,
    &[
        Printed::Expansion
            .abilities(&[Ability::spell()
                .target(&TargetSpec::one(
                    TargetKind::Spell,
                    Filter::All(&[instant_or_sorcery(), mana_value_at_most(4)]),
                ))
                .effect(&copy_spell(target()))])
            .wordings(&[Wording::of(0).joined(&[Join::Stop])]),
        Printed::Explosion.abilities(&[Ability::spell()
            .targeting(&[TargetSpec::any_target(), TargetSpec::player()])
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::X,
                },
                Effect::Draw {
                    player: nth_target_player(1),
                    count: Amount::X,
                },
            ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
