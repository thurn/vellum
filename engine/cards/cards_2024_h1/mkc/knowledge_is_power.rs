// Generated from the card store by `just card header`: notes go below the end marker.
//! Knowledge Is Power {3}{W}{U}
//! Enchantment
//!
//! Creatures you control get +X/+X, where X is the number of cards you've drawn this turn.
// End of the generated card header.
// Provisional (unread 9de452ef3db5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnowledgeIsPower
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            &Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            PtSigns::Plus,
        )],
    })
    .where_x()])
    .card();
