// Generated from the card store by `just card header`: notes go below the end marker.
//! Chakram Slinger {4}{R}
//! Creature — Human Warrior, 2/4
//!
//! Partner with Chakram Retriever (When this creature enters, target player may put Chakram
//! Retriever into their hand from their library, then shuffle.)
//! {R}, {T}: This creature deals 2 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 587b7368fa2c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChakramSlinger
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Chakram Retriever")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Chakram Retriever"),
        )),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
