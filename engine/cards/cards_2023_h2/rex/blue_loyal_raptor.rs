// Generated from the card store by `just card header`: notes go below the end marker.
//! Blue, Loyal Raptor {2}{G}{U}
//! Legendary Creature — Dinosaur, 5/4
//!
//! Partner with Owen Grady, Raptor Trainer (When this creature enters, target player may put Owen
//! into their hand from their library, then shuffle.)
//! For each kind of counter on Blue, Loyal Raptor, each other Dinosaur you control enters with a
//! counter of that kind on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOUR_DINOSAURS: Filter = Filter::All(&[Filter::Subtype(Subtype::Dinosaur), yours()]);

pub static CARD: CardDef = Printed::BlueLoyalRaptor
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Owen Grady, Raptor Trainer")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Owen Grady, Raptor Trainer"),
        )),
        Ability::replacing(&Replacement::others_enter_with_each_counter_kind_on(
            this(),
            &YOUR_DINOSAURS,
        )),
    ])
    .card();
