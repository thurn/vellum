// Generated from the card store by `just card header`: notes go below the end marker.
//! Blaring Recruiter {3}{W}
//! Creature — Elf Warrior, 2/2
//!
//! Partner with Blaring Captain (When this creature enters, target player may put Blaring Captain
//! into their hand from their library, then shuffle.)
//! {2}{W}: Create a 1/1 white Warrior creature token.
// End of the generated card header.
// Provisional (unread 0cbd529c5827, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Blaring Recruiter
static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::BlaringRecruiter
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Blaring Captain")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Blaring Captain"),
        )),
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&create_tokens(you(), &WARRIOR, 1)),
    ])
    .card()
    .creating(&[&WARRIOR]);
