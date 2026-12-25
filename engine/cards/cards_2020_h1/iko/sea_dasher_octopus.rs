// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea-Dasher Octopus {1}{U}{U}
//! Creature — Octopus, 2/2
//!
//! Mutate {1}{U} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Flash
//! Whenever this creature deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread 6c71af33aa9e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaDasherOctopus
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{1}{U}"), 1)])
    .card();
