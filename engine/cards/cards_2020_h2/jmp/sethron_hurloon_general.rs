// Generated from the card store by `just card header`: notes go below the end marker.
//! Sethron, Hurloon General {3}{R}{R}
//! Legendary Creature — Minotaur Warrior, 4/4
//!
//! Whenever Sethron or another nontoken Minotaur you control enters, create a 2/3 red Minotaur
//! creature token.
//! {2}{B/R}: Minotaurs you control get +1/+0 and gain menace and haste until end of turn. ({B/R}
//! can be paid with either {B} or {R}.)
// End of the generated card header.
// Provisional (unread 7a2310a91edf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sethron, Hurloon General
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Minotaur),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static MINOTAUR: CardDef = Token::MinotaurToken.card();

pub static CARD: CardDef = Printed::SethronHurloonGeneral
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &MINOTAUR, 1)),
        Ability::activated(Cost::mana(mana("{B/R}{2}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Minotaur),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE.union(Keywords::HASTE)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&MINOTAUR]);
