// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Magus Sisters {4}{G}
//! Enchantment Creature — Saga Faerie, 5/5
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II, III — Choose one at random —
//! • Combine Powers! — Put three +1/+1 counters on target creature.
//! • Defense! — Put a shield counter on target creature. You gain 3 life.
//! • Fight! — This creature fights up to one target creature an opponent controls.
//! Haste
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose_one_at_random(&[
    Mode::new(
        &add_counters(target(), CounterKind::PlusOne, 3),
        &[TargetSpec::permanent(creature())],
    )
    .costed(ManaCost::NONE, Some("Combine Powers!")),
    Mode::new(
        &sequence(&[
            add_counters(target(), CounterKind::Shield, 1),
            gain_life(you(), 3),
        ]),
        &[TargetSpec::permanent(creature())],
    )
    .costed(ManaCost::NONE, Some("Defense!")),
    Mode::new(
        &fight(this(), target()),
        &[TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
        )],
    )
    .costed(ManaCost::NONE, Some("Fight!")),
]);

pub static CARD: CardDef = Printed::SummonMagusSisters
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::modal_chapter(1, 3, &MODES)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
