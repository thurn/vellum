// Generated from the card store by `just card header`: notes go below the end marker.
//! Silvar, Devourer of the Free {3}{B}{R}
//! Legendary Creature — Cat Nightmare, 4/2
//!
//! Partner with Trynn, Champion of Freedom (When this creature enters, target player may put Trynn
//! into their hand from their library, then shuffle.)
//! Menace
//! Sacrifice a Human: Put a +1/+1 counter on Silvar. It gains indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 70e767bb849d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilvarDevourerOfTheFree
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Trynn, Champion of Freedom")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Trynn, Champion of Freedom"),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Human,
        ))]))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
