// Generated from the card store by `just card header`: notes go below the end marker.
//! Squirrel Wrangler {2}{G}{G}
//! Creature — Human Druid, 2/2
//!
//! {1}{G}, Sacrifice a land: Create two 1/1 green Squirrel creature tokens.
//! {1}{G}, Sacrifice a land: Squirrel creatures get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread a9d80edfe0f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Squirrel Wrangler
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::SquirrelWrangler
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::sacrifice(Filter::Types(Types::LAND))],
        ))
        .effect(&create_tokens(you(), &SQUIRREL, 2)),
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::sacrifice(Filter::Types(Types::LAND))],
        ))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Squirrel),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&SQUIRREL]);
