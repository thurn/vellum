// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep Forest Hermit {3}{G}{G}
//! Creature — Elf Druid, 1/1
//!
//! Vanishing 3 (This creature enters with three time counters on it. At the beginning of your
//! upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
//! When this creature enters, create four 1/1 green Squirrel creature tokens.
//! Squirrels you control get +1/+1.
// End of the generated card header.
// Provisional (unread 9c1661c1fd75, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Deep Forest Hermit
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::DeepForestHermit
    .abilities(&[
        Ability::vanishing(3),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        when_enters(&create_tokens(you(), &SQUIRREL, 4)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Squirrel),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card()
    .creating(&[&SQUIRREL]);
