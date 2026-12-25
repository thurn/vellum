// Generated from the card store by `just card header`: notes go below the end marker.
//! Ich-Tekik, Salvage Splicer {4}{G}
//! Legendary Creature — Phyrexian Human Artificer, 1/1
//!
//! When Ich-Tekik enters, create a 3/3 colorless Phyrexian Golem artifact creature token.
//! Whenever an artifact is put into a graveyard from the battlefield, put a +1/+1 counter on
//! Ich-Tekik and a +1/+1 counter on each Golem you control.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread aa360da8e09c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ich-Tekik, Salvage Splicer
static PHYREXIAN_GOLEM: CardDef = Token::PhyrexianGolemToken.card();

pub static CARD: CardDef = Printed::IchTekikSalvageSplicer
    .abilities(&[
        when_enters(&create_tokens(you(), &PHYREXIAN_GOLEM, 1)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            add_counters(
                permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Golem),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
        ])),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::AndShared])])
    .card()
    .creating(&[&PHYREXIAN_GOLEM]);
