// Generated from the card store by `just card header`: notes go below the end marker.
//! Chakram Retriever {4}{U}
//! Creature — Elemental Dog, 2/4
//!
//! Partner with Chakram Slinger (When this creature enters, target player may put Chakram Slinger
//! into their hand from their library, then shuffle.)
//! Whenever you cast a spell during your turn, untap target creature.
// End of the generated card header.
// Provisional (unread a56f946757ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChakramRetriever
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Chakram Slinger")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Chakram Slinger"),
        )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_while(&Condition::TurnOf(Players::You))
            .target(&TargetSpec::creature())
            .effect(&Effect::Untap(target())),
    ])
    .card();
