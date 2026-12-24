// Generated from the card store by `just card header`: notes go below the end marker.
//! Gothmog, Morgul Lieutenant {3}{B}
//! Legendary Creature — Human Soldier, 3/3
//!
//! When Gothmog enters, amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an
//! Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
//! Creature tokens you control have deathtouch.
// End of the generated card header.
// Provisional (unread e039456fa9ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GothmogMorgulLieutenant
    .abilities(&[
        when_enters(&amass(crate::tokens::ORCS, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
    ])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
