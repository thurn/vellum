// Generated from the card store by `just card header`: notes go below the end marker.
//! Blaring Captain {3}{B}
//! Creature — Azra Warrior, 2/2
//!
//! Partner with Blaring Recruiter (When this creature enters, target player may put Blaring
//! Recruiter into their hand from their library, then shuffle.)
//! Whenever this creature attacks, attacking Warriors get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 256d8116d6a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlaringCaptain
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Blaring Recruiter")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Blaring Recruiter"),
        )),
        whenever_attacks(&modify(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Warrior),
                Filter::Attacking,
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
