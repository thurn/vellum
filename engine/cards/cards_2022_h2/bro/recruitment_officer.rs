// Generated from the card store by `just card header`: notes go below the end marker.
//! Recruitment Officer {W}
//! Creature — Human Soldier, 2/1
//!
//! {3}{W}: Look at the top four cards of your library. You may reveal a creature card with mana
//! value 3 or less from among them and put it into your hand. Put the rest on the bottom of your
//! library in a random order.
// End of the generated card header.
// Phase draft 69edd82fae13: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecruitmentOfficer
    .abilities(
        &[Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::All(&[
                Filter::Types(Types::CREATURE),
                mana_value_at_most(3),
            ]))),
            LibraryOrder::Random,
        ))],
    )
    .card();
