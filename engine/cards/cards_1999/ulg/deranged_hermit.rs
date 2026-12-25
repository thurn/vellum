// Generated from the card store by `just card header`: notes go below the end marker.
//! Deranged Hermit {3}{G}{G}
//! Creature — Elf, 1/1
//!
//! Echo {3}{G}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, create four 1/1 green Squirrel creature tokens.
//! Squirrel creatures get +1/+1.
// End of the generated card header.
// Provisional (unread c4199bb0d84a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Deranged Hermit
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::DerangedHermit
    .abilities(&[
        Ability::echo(mana("{3}{G}{G}")),
        when_enters(&create_tokens(you(), &SQUIRREL, 4)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Squirrel),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card()
    .creating(&[&SQUIRREL]);
