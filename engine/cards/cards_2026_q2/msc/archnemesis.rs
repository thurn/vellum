// Generated from the card store by `just card header`: notes go below the end marker.
//! Archnemesis {1}{U}{B}
//! Enchantment — Aura
//!
//! Enchant opponent
//! Whenever you attack enchanted player, that player loses 2 life. You draw a card and gain 2 life.
//! Whenever a player attacks you, you may attach this Aura to that player.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENCHANTED_ATTACKED: Trigger = Trigger::attack_with(
    Players::You,
    Filter::Any,
    Declared::ANY.at_enchanted_player(),
);
const ATTACKS_YOU: Trigger =
    Trigger::attack_with(Players::EachPlayer, Filter::Any, Declared::ANY.at_you());

pub static CARD: CardDef = Printed::Archnemesis
    .abilities(&[
        Ability::spell().target(&TargetSpec::opponent()),
        Ability::triggered(&ENCHANTED_ATTACKED).effect(&sequence(&[
            lose_life(Players::ThatPlayer, 2),
            draw(you(), 1),
            gain_life(you(), 2),
        ])),
        Ability::triggered(&ATTACKS_YOU)
            .effect(&may(you(), &attach_to_player(this(), Players::ThatPlayer))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
