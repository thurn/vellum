// Generated from the card store by `just card header`: notes go below the end marker.
//! Merry, Warden of Isengard {1}{G}{W}
//! Legendary Creature — Halfling Advisor, 1/4
//!
//! Partner with Pippin, Warden of Isengard (When this creature enters, target player may put Pippin
//! into their hand from their library, then shuffle.)
//! Whenever one or more artifacts you control enter, create a 1/1 white Soldier creature token with
//! lifelink. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread d811a2ccd2c6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Merry, Warden of Isengard
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
)
.batched();
static SOLDIER: CardDef = Token::SoldierToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::MerryWardenOfIsengard
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Pippin, Warden of Isengard")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Pippin, Warden of Isengard"),
        )),
        Ability::triggered(&TRIGGER_0)
            .triggers_once_each_turn()
            .effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
