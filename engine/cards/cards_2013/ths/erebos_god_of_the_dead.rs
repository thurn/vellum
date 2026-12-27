// Generated from the card store by `just card header`: notes go below the end marker.
//! Erebos, God of the Dead {3}{B}
//! Legendary Enchantment Creature — God, 5/7
//!
//! Indestructible
//! As long as your devotion to black is less than five, Erebos isn't a creature. (Each {B} in the
//! mana costs of permanents you control counts toward your devotion to black.)
//! Your opponents can't gain life.
//! {1}{B}, Pay 2 life: Draw a card.
// End of the generated card header.
// Provisional (unread 3f4b54c29c88, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErebosGodOfTheDead
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::BLACK,
                },
                Comparison::LessThan,
                Amount::Fixed(5),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::Life(2)])).effect(&draw(you(), 1)),
    ])
    .card();
