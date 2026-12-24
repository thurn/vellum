// Generated from the card store by `just card header`: notes go below the end marker.
//! Call of the Full Moon {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+2 and has trample. (It can deal excess combat damage to the player
//! or planeswalker it's attacking.)
//! At the beginning of each upkeep, if a player cast two or more spells last turn, sacrifice this
//! Aura.
// End of the generated card header.
// Provisional (unread 53f95d3504a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallOfTheFullMoon
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Most(
                    Players::EachPlayer,
                    &Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn),
                ),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&sacrifice(this())),
    ])
    .card();
