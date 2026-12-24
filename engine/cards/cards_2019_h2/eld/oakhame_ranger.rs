// Generated from the card store by `just card header`: notes go below the end marker.
//! Oakhame Ranger {G/W}{G/W}{G/W}{G/W}
//! Creature — Elf Knight Ranger, 2/2
//!
//! {T}: Creatures you control get +1/+1 until end of turn.
//!
//! Bring Back {G/W}{G/W}{G/W}{G/W}
//! Sorcery — Adventure
//!
//! Create two 1/1 white Human creature tokens. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Provisional (unread b99d41580b8c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Oakhame Ranger // Bring Back
static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::OakhameRanger,
    PrintedShape::OakhameRanger,
    &[
        Printed::OakhameRanger.abilities(&[Ability::activated(Cost::TAP).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))]),
        Printed::BringBack.abilities(&[Ability::spell().effect(&create_tokens(you(), &HUMAN, 2))]),
    ],
)
.creating(&[&HUMAN]);
