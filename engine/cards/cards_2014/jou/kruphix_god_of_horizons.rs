// Generated from the card store by `just card header`: notes go below the end marker.
//! Kruphix, God of Horizons {3}{G}{U}
//! Legendary Enchantment Creature — God, 4/7
//!
//! Indestructible
//! As long as your devotion to green and blue is less than seven, Kruphix isn't a creature.
//! You have no maximum hand size.
//! If you would lose unspent mana, that mana becomes colorless instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KruphixGodOfHorizons
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::GREEN.union(Colors::BLUE),
                },
                Comparison::LessThan,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::unspent_mana_becomes(ManaColor::Colorless)),
            when: When::AsUsual,
        }),
    ])
    .card();
