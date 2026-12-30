// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Burn {X}{2}{B}
//! Sorcery
//!
//! Spend only black and/or red mana on X.
//! Soul Burn deals X damage to any target. You gain life equal to the damage dealt, but not more
//! than the amount of {B} spent on X, the player's life total before the damage was dealt, the
//! planeswalker's loyalty before the damage was dealt, or the creature's toughness.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PaidAmount, SpecIx};

// What the target's player, planeswalker or creature had before the damage. Only the one that the
// target is adds anything but 0.
const HAD_BEFORE: &Amount = &Amount::Sum(
    &Amount::Life(Players::Target(SpecIx::new(0))),
    &Amount::Sum(
        &Amount::Toughness(Objects::Target(SpecIx::new(0))),
        &Amount::Sum(
            &Amount::Counters(Objects::Target(SpecIx::new(0)), CounterKind::Loyalty),
            // A battle has no such cap, so it saves far more than can be dealt to it.
            &Amount::Times(
                255,
                &Amount::Counters(Objects::Target(SpecIx::new(0)), CounterKind::Defense),
            ),
        ),
    ),
);

// The lesser of the damage dealt and what was saved: what was dealt less what it was dealt over that.
const DEALT: &Amount = &Amount::Difference(
    &Amount::ThatMany,
    &Amount::Difference(&Amount::ThatMany, &Amount::Carried),
);

pub static CARD: CardDef = Printed::SoulBurn
    .additional_cost(&[CostPart::SpendOnlyOnXColors(
        Colors::BLACK.union(Colors::RED),
    )])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&with_saved_count(
            HAD_BEFORE,
            &sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::X,
                },
                // And no more than the black mana spent on X, the lesser of the two in the same way.
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Difference(
                        DEALT,
                        &Amount::Difference(
                            DEALT,
                            &Amount::Paid(PaidAmount::ColorSpentOnX(ManaColor::Black)),
                        ),
                    ),
                },
            ]),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BURN: &str = Card::SoulBurn;
    const SWAMP: &str = Card::Swamp;
    const MOUNTAIN: &str = Card::Mountain;
    const FOREST: &str = Card::Forest;

    const fn burn(name: &'static str, lands: &'static [&'static str]) -> Scenario {
        Scenario::new(name).battlefield(P0, lands).hand(P0, &[BURN])
    }

    pub const SCENARIOS: &[Scenario] = &[
        burn(
            "red mana pays the generic part, so all of X is black",
            &[SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN],
        )
        .actions(&[
            ME.casts(BURN),
            ME.x(3),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.life(23),
        ]),
        burn(
            "the black mana of the mana cost is not spent on X",
            &[SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .actions(&[
            ME.casts(BURN),
            ME.x(3),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.life(21),
        ]),
        burn(
            "green mana pays the generic part and never X",
            &[SWAMP, SWAMP, MOUNTAIN, FOREST, FOREST, FOREST],
        )
        .actions(&[
            ME.casts(BURN),
            ME.x(2),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.life(21),
        ]),
        burn(
            "the life gained is at most the creature's toughness",
            &[SWAMP; 6],
        )
        .battlefield(P1, &[Prop::Vanilla])
        .actions(&[
            ME.casts(BURN),
            ME.x(3),
            ME.targets(Prop::Vanilla),
            Resolve,
            THEM.controls(Prop::Vanilla, 0),
            ME.life(21),
        ]),
        burn(
            "a copy had no mana spent on X, so it gains no life",
            &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN],
        )
        .interaction(&[Card::Reverberate])
        .hand(P0, &[BURN, Card::Reverberate])
        .actions(&[
            ME.casts(BURN),
            ME.x(2),
            ME.targets_player(THEM),
            ME.casts(Card::Reverberate),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.life(20),
            Resolve,
            THEM.life(16),
            ME.life(22),
        ]),
        burn(
            "the life gained is at most the planeswalker's loyalty",
            &[SWAMP; 8],
        )
        .battlefield(P1, &[Prop::Planeswalker])
        .actions(&[
            ME.casts(BURN),
            ME.x(5),
            ME.targets(Prop::Planeswalker),
            Resolve,
            THEM.controls(Prop::Planeswalker, 0),
            ME.life(23),
        ]),
    ];
}
