// Generated from the card store by `just card header`: notes go below the end marker.
//! Jan Jansen, Chaos Crafter {R}{W}{B}
//! Legendary Creature — Gnome Artificer, 3/3
//!
//! Haste
//! {T}, Sacrifice an artifact creature: Create two Treasure tokens.
//! {T}, Sacrifice a noncreature artifact: Create two 1/1 colorless Construct artifact creature
//! tokens.
// End of the generated card header.
// Provisional (unread 068ac9752221, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Jan Jansen, Chaos Crafter
use crate::tokens::TREASURE;
static CONSTRUCT: CardDef = Token::ConstructTokenC.card();

pub static CARD: CardDef = Printed::JanJansenChaosCrafter
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ])),
        ]))
        .effect(&create_tokens(you(), &TREASURE, 2)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ])),
        ]))
        .effect(&create_tokens(you(), &CONSTRUCT, 2)),
    ])
    .card()
    .creating(&[&TREASURE, &CONSTRUCT]);
