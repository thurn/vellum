// Generated from the card store by `just card header`: notes go below the end marker.
//! Glistening Oil {B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has infect.
//! At the beginning of your upkeep, put a -1/-1 counter on enchanted creature.
//! When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread 2c491c2a7d6a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::GlisteningOil
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::INFECT)],
            }),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(Objects::AttachedTo, CounterKind::MinusOne, 1)),
            Ability::triggered(&Trigger::DIES)
                .effect(&return_to_hand(that_card_from_your_graveyard())),
        ])
        .card();
