// Generated from the card store by `just card header`: notes go below the end marker.
//! Horn of Gondor {3}
//! Legendary Artifact
//!
//! When Horn of Gondor enters, create a 1/1 white Human Soldier creature token.
//! {3}, {T}: Create X 1/1 white Human Soldier creature tokens, where X is the number of Humans you
//! control.
// End of the generated card header.
// Provisional (unread a08864a23631, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Horn of Gondor
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::HornOfGondor
    .abilities(&[
        when_enters(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &HUMAN_SOLDIER,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Human),
                    Filter::Whose(&Players::You),
                ]))),
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
