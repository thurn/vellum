// Generated from the card store by `just card header`: notes go below the end marker.
//! Krovikan Whispers {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Cumulative upkeep {U} or {B} (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! You control enchanted creature.
//! When this Aura is put into a graveyard from the battlefield, you lose 2 life for each age
//! counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrovikanWhispers
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::cumulative_upkeep(Cost::mana(mana("{U/B}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::triggered(&Trigger::DIES).effect(&Effect::LoseLife {
            player: you(),
            amount: Amount::Times(2, &Amount::Counters(Objects::This, CounterKind::Age)),
        }),
    ])
    .wordings(&[Wording::of(3).says_you().refers(&[(1, Reference::It)])])
    .card();
