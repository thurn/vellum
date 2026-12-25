// Generated from the card store by `just card header`: notes go below the end marker.
//! Pippin, Warden of Isengard {B}{G}
//! Legendary Creature — Halfling Advisor, 2/2
//!
//! Partner with Merry, Warden of Isengard (When this creature enters, target player may put Merry
//! into their hand from their library, then shuffle.)
//! {1}, {T}: Create a Food token.
//! {T}, Sacrifice four Foods: Other creatures you control get +3/+3 and gain haste until end of
//! turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 60b2140904cf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::PippinWardenOfIsengard
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Merry, Warden of Isengard")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Merry, Warden of Isengard"),
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &FOOD,
            1,
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_n(Filter::Subtype(Subtype::Food), 4),
        ]))
        .as_a_sorcery()
        .effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&FOOD]);
