// Generated from the card store by `just card header`: notes go below the end marker.
//! Timin, Youthful Geist {4}{U}
//! Legendary Creature — Spirit, 3/4
//!
//! Partner with Rhoda, Geist Avenger (When this creature enters, target player may put Rhoda into
//! their hand from their library, then shuffle.)
//! Flying
//! At the beginning of each combat, tap up to one target creature.
// End of the generated card header.
// Provisional (unread ee97f2c7a228, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TiminYouthfulGeist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Rhoda, Geist Avenger")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Rhoda, Geist Avenger"),
        )),
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::Tap(target())),
    ])
    .card();
