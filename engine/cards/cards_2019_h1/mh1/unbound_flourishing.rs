// Generated from the card store by `just card header`: notes go below the end marker.
//! Unbound Flourishing {2}{G}
//! Enchantment
//!
//! Whenever you cast a permanent spell with a mana cost that contains {X}, double the value of X.
//! Whenever you cast an instant or sorcery spell or activate an ability, if that spell's mana cost
//! or that ability's activation cost contains {X}, copy that spell or ability. You may choose new
//! targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A mana ability with {X} in its cost, which only Wizard's Rockets has, is activated too, but
/// doesn't trigger this yet (`data/card-escalations.json`).
const ACTIVATES: Trigger = Trigger::activates(Players::You);

pub static CARD: CardDef = Printed::UnboundFlourishing
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::casts(
                    Players::You,
                    Filter::All(&[Filter::Types(Types::PERMANENT), Filter::ManaCostHasX]),
                )
            },
        )
        .effect(&double_x(Objects::TriggeredOn)),
        Ability::triggered(
            &const { Trigger::casts(Players::You, instant_or_sorcery()).also(&ACTIVATES) },
        )
        .only_if(&Condition::ActivationCostHasX)
        .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();
