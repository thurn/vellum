// Generated from the card store by `just card header`: notes go below the end marker.
//! Hollow Scavenger {2}{G}
//! Creature — Wolf, 3/2
//!
//! {1}, Sacrifice a Food: This creature gets +2/+2 until end of turn. Activate only once each turn.
//!
//! Bakery Raid {G}
//! Sorcery — Adventure
//!
//! Create a Food token. (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Phase draft d9b53cf4afa0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = card_with_shape(
    Card::HollowScavenger,
    PrintedShape::HollowScavenger,
    &[
        Printed::HollowScavenger.abilities(&[Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Food))],
        ))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))]),
        Printed::BakeryRaid.abilities(&[Ability::spell().effect(&create_tokens(you(), &FOOD, 1))]),
    ],
)
.creating(&[&FOOD]);
