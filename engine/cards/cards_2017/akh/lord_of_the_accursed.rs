// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord of the Accursed {2}{B}
//! Creature — Zombie, 2/3
//!
//! Other Zombies you control get +1/+1.
//! {1}{B}, {T}: All Zombies gain menace until end of turn.
// End of the generated card header.
// Provisional (unread 7a8643c72c13, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LordOfTheAccursed
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::Subtype(Subtype::Zombie)),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
