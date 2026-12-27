// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloud Key {3}
//! Artifact
//!
//! As this artifact enters, choose artifact, creature, enchantment, instant, or sorcery.
//! Spells you cast of the chosen type cost {1} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOICES: Filter = Filter::Types(
    Types::ARTIFACT
        .union(Types::CREATURE)
        .union(Types::ENCHANTMENT)
        .union(Types::INSTANT)
        .union(Types::SORCERY),
);

pub static CARD: CardDef = Printed::CloudKey
    .abilities(&[
        Ability::replacing(&Replacement::choose_card_type_as_enters_among(&CHOICES)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Chosen(ChosenKind::CardType),
            SpellCost::Less(1),
        )),
    ])
    .card();
