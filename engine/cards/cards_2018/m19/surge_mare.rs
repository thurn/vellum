// Generated from the card store by `just card header`: notes go below the end marker.
//! Surge Mare {U}{U}
//! Creature — Horse Fish, 0/5
//!
//! This creature can't be blocked by green creatures.
//! Whenever this creature deals damage to an opponent, you may draw a card. If you do, discard a
//! card.
//! {1}{U}: This creature gets +2/-2 until end of turn.
// End of the generated card header.
// Phase draft 1df92ccfed49: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurgeMare
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Colors(Colors::GREEN)),
        )),
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
