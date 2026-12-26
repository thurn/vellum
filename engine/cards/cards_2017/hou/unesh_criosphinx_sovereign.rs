// Generated from the card store by `just card header`: notes go below the end marker.
//! Unesh, Criosphinx Sovereign {4}{U}{U}
//! Legendary Creature — Sphinx, 4/4
//!
//! Flying
//! Sphinx spells you cast cost {2} less to cast.
//! Whenever Unesh or another Sphinx you control enters, reveal the top four cards of your library.
//! An opponent separates those cards into two piles. Put one pile into your hand and the other into
//! your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SPHINX_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Sphinx),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::UneshCriosphinxSovereign
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Sphinx),
            SpellCost::Less(2),
        )),
        Ability::triggered(&SPHINX_ENTERS).effect(&dig_looking(
            you(),
            Amount::Fixed(4),
            Taken::OpponentSeparatesPiles,
            LibraryRest::Graveyard,
        )),
    ])
    .card();
