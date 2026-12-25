// Generated from the card store by `just card header`: notes go below the end marker.
//! Jolene, Plundering Pugilist {1}{R}{G}
//! Legendary Creature — Human Mercenary, 4/2
//!
//! Whenever you attack with one or more creatures with power 4 or greater, create a Treasure token.
//! {1}{R}, Sacrifice a Treasure: Jolene deals 1 damage to any target.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::attack_with(
    Players::You,
    Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
    Declared::at_least(1),
);

pub static CARD: CardDef = Printed::JolenePlunderingPugilist
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Treasure))],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
    ])
    .card()
    .creating(&[&TREASURE]);
