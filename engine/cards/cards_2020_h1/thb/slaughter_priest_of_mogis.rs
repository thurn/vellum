// Generated from the card store by `just card header`: notes go below the end marker.
//! Slaughter-Priest of Mogis {B}{R}
//! Creature — Minotaur Shaman, 2/2
//!
//! Whenever you sacrifice a permanent, this creature gets +2/+0 until end of turn.
//! {2}, Sacrifice another creature or an enchantment: This creature gains first strike until end of
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlaughterPriestOfMogis
    .abilities(&[
        Ability::triggered(
            &const { Trigger::sacrifices(Players::You, vellum_card::Subject::A(Filter::Any)) },
        )
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice(Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::ANOTHER]),
                Filter::Types(Types::ENCHANTMENT),
            ]))],
        ))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
