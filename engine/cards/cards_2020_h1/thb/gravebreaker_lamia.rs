// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravebreaker Lamia {4}{B}
//! Enchantment Creature — Snake Lamia, 4/4
//!
//! Lifelink
//! When this creature enters, search your library for a card, put it into your graveyard, then
//! shuffle.
//! Spells you cast from your graveyard cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 62c1ceb2c19c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravebreakerLamia
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        when_enters(&search(you(), Filter::Any, Found::IntoGraveyard)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::InZone(Zone::Graveyard),
            SpellCost::Less(1),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
