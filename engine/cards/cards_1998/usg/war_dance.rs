// Generated from the card store by `just card header`: notes go below the end marker.
//! War Dance {G}
//! Enchantment
//!
//! At the beginning of your upkeep, you may put a verse counter on this enchantment.
//! Sacrifice this enchantment: Target creature gets +X/+X until end of turn, where X is the number
//! of verse counters on this enchantment.
// End of the generated card header.
// Provisional (unread 434c80a4895d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarDance
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Verse, 1))),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Counters(Objects::This, CounterKind::Verse),
                    &Amount::Counters(Objects::This, CounterKind::Verse),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
