// Generated from the card store by `just card header`: notes go below the end marker.
//! Torch Song {2}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, you may put a verse counter on this enchantment.
//! {2}{R}, Sacrifice this enchantment: It deals X damage to any target, where X is the number of
//! verse counters on this enchantment.
// End of the generated card header.
// Provisional (unread 54e66b829e49, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::TorchSong
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Verse, 1))),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::SACRIFICE]))
            .where_x()
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Counters(Objects::This, CounterKind::Verse),
            }),
    ])
    .card();
