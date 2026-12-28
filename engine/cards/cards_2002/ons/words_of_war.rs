// Generated from the card store by `just card header`: notes go below the end marker.
//! Words of War {2}{R}
//! Enchantment
//!
//! {1}: The next time you would draw a card this turn, this enchantment deals 2 damage to any
//! target instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WordsOfWar
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::any_target())
        .effect(&replace_next_draw(you(), &deal_damage_to_any_target(2)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("it deals the damage after it has left")
        .interaction(&[Card::Naturalize, Card::Divination])
        .battlefield(
            P0,
            &[
                Card::WordsOfWar,
                Card::Mountain,
                Card::Forest,
                Card::Forest,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .hand(P0, &[Card::Naturalize, Card::Divination])
        .library(P0, &[Card::Island, Card::Island])
        .actions(&[
            ME.activates(Card::WordsOfWar, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(Card::Naturalize),
            Resolve,
            ME.casts(Card::Divination),
            Resolve,
            THEM.life(18),
            ME.has(Zone::Hand, Card::Island, 1),
        ])];
}
