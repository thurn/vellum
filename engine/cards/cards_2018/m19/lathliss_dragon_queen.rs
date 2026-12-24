// Generated from the card store by `just card header`: notes go below the end marker.
//! Lathliss, Dragon Queen {4}{R}{R}
//! Legendary Creature — Dragon, 6/6
//!
//! Flying
//! Whenever another nontoken Dragon you control enters, create a 5/5 red Dragon creature token with
//! flying.
//! {1}{R}: Dragons you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread a8051c05e73e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lathliss, Dragon Queen
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static DRAGON: CardDef = Token::DragonTokenR55.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LathlissDragonQueen
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &DRAGON, 1)),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dragon),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&DRAGON]);
