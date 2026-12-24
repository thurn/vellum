// Generated from the card store by `just card header`: notes go below the end marker.
//! Screamer-Killer {4}{R}
//! Creature — Tyranid, 5/5
//!
//! Trample
//! Bio-Plasmic Scream — Whenever you cast a creature spell with mana value 5 or greater, this
//! creature deals 5 damage to any target.
// End of the generated card header.
// Provisional (unread 951704f72160, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const { Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_least(5)]) },
);

pub static CARD: CardDef = Printed::ScreamerKiller
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(5))])
    .flavor_words(&[FlavorWord::new(0, "Bio-Plasmic Scream")])
    .card();
