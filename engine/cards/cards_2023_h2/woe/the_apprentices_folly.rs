// Generated from the card store by `just card header`: notes go below the end marker.
//! The Apprentice's Folly {2}{U}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Choose target nontoken creature you control that doesn't have the same name as a token
//! you control. Create a token that's a copy of it, except it isn't legendary, is a Reflection in
//! addition to its other types, and has haste.
//! III — Sacrifice all Reflections you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TOKEN_YOU_CONTROL: Filter = Filter::All(&[Filter::Token, yours()]);

pub static CARD: CardDef = Printed::TheApprenticesFolly
    .abilities(&[
        Ability::chapters::<1, 2>()
            .target(&TargetSpec::permanent(Filter::All(&[
                nontoken(),
                creature(),
                yours(),
                Filter::Not(&Filter::SharesNameWithAnother(&TOKEN_YOU_CONTROL)),
            ])))
            .effect(&create_copy_except(you(), target(), ExceptIx::new(0))),
        Ability::chapter(3).effect(&sacrifice(permanents(Filter::All(&[
            Filter::Subtype(Subtype::Reflection),
            yours(),
        ])))),
    ])
    .excepts(&[CopyException(&[
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
        CopyChange::AddSubtype(Subtype::Reflection),
        CopyChange::AddKeywords(Keywords::HASTE),
    ])])
    .card();
