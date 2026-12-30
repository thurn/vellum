// Generated from the card store by `just card header`: notes go below the end marker.
//! Sailors' Bane {7}{U}{U}
//! Creature — Dragon Turtle, 7/7
//!
//! This spell costs {1} less to cast for each card you own in exile and in your graveyard that's an
//! instant card, a sorcery card, or a card that has an Adventure.
//! Ward {4} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {4}.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INSTANT_SORCERY_OR_ADVENTURE: Filter =
    Filter::AnyOf(&[instant_or_sorcery(), Filter::HasAdventure]);

const OWNED_CARDS: Objects = Objects::And(
    &Objects::All {
        zone: Zone::Exile,
        filter: Filter::All(&[Filter::Owned(&Players::You), INSTANT_SORCERY_OR_ADVENTURE]),
    },
    &cards_in(Zone::Graveyard, &Players::You, INSTANT_SORCERY_OR_ADVENTURE),
);

pub static CARD: CardDef = Printed::SailorsBane
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&OWNED_CARDS)),
        ))
        .on_the_stack(),
        Ability::ward(Cost::mana(mana("{4}"))),
    ])
    .card();
