// Generated from the card store by `just card header`: notes go below the end marker.
//! Anax, Hardened in the Forge {1}{R}{R}
//! Legendary Enchantment Creature — Demigod, */3
//!
//! Anax's power is equal to your devotion to red. (Each {R} in the mana costs of permanents you
//! control counts toward your devotion to red.)
//! Whenever Anax or another nontoken creature you control dies, create a 1/1 red Satyr creature
//! token with "This token can't block." If the creature had power 4 or greater, create two of those
//! tokens instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Anax, Hardened in the Forge
static SATYR: CardDef = Token::SatyrToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::AnaxHardenedInTheForge
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Devotion {
                players: Players::You,
                colors: Colors::RED,
            })],
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::ThisOr(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
                yours(),
            ])),
        ))
        .effect(&if_else(
            Condition::Compare(
                Amount::Power(Objects::TriggeredOn),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
            &create_tokens(you(), &SATYR, 2),
            &create_tokens(you(), &SATYR, 1),
        )),
    ])
    .card()
    .creating(&[&SATYR]);
