// Generated from the card store by `just card header`: notes go below the end marker.
//! Drain Life {X}{1}{B}
//! Sorcery
//!
//! Spend only black mana on X.
//! Drain Life deals X damage to any target. You gain life equal to the damage dealt, but not more
//! life than the player's life total before the damage was dealt, the planeswalker's loyalty before
//! the damage was dealt, or the creature's toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DrainLife
    .additional_cost(&[CostPart::SpendOnlyOnX(ManaColor::Black)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&with_saved_count(
            &HAD_BEFORE_DAMAGE,
            &sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::X,
                },
                // The lesser of the damage dealt and what was saved: what was dealt less what it
                // was dealt over that.
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Difference(
                        &Amount::ThatMany,
                        &Amount::Difference(&Amount::ThatMany, &Amount::Carried),
                    ),
                },
            ]),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRAIN: &str = Card::DrainLife;
    // On its controller's turn, a 4/4 creature that is still a planeswalker with 4 loyalty. It
    // prevents all damage to itself unless damage can't be prevented.
    const GIDEON: &str = Card::GideonBlackblade;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "an animated planeswalker caps the life at the lesser of loyalty and toughness",
    )
    .interaction(&[GIDEON, Card::FlaringPain, Card::Shock])
    .battlefield(
        P0,
        &[
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            GIDEON,
        ],
    )
    .hand(P0, &[DRAIN, Card::FlaringPain, Card::Shock])
    .actions(&[
        ME.casts(Card::FlaringPain),
        Resolve,
        ME.casts(Card::Shock),
        ME.targets(GIDEON),
        Resolve,
        ME.has_loyalty(GIDEON, 2),
        ME.casts(DRAIN),
        ME.x(4),
        ME.targets(GIDEON),
        Resolve,
        ME.controls(GIDEON, 0),
        ME.life(22),
    ])];
}
