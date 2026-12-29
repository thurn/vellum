// Generated from the card store by `just card header`: notes go below the end marker.
//! Xolatoyac, the Smiling Flood {4}{G}{U}
//! Legendary Creature — Salamander Serpent, 6/6
//!
//! Whenever Xolatoyac enters or attacks, put a flood counter on target land. That land is an Island
//! in addition to its other types for as long as it has a flood counter on it.
//! At the beginning of your end step, untap each permanent you control with a counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

pub static CARD: CardDef = Printed::XolatoyacTheSmilingFlood
    .abilities(&[
        Ability::triggered(&ENTERS_OR_ATTACKS)
            .target(&TargetSpec::permanent(land()))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Flood, 1),
                modify(
                    target(),
                    &[Modification::AddSubtype(Subtype::Island)],
                    Duration::WhileAffectedHas(CounterKind::Flood),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Untap(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
