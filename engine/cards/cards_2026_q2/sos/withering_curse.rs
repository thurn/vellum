// Generated from the card store by `just card header`: notes go below the end marker.
//! Withering Curse {1}{B}{B}
//! Sorcery
//!
//! All creatures get -2/-2 until end of turn.
//! Infusion — If you gained life this turn, destroy all creatures instead.
// End of the generated card header.
// Provisional (unread a77253b23b10, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitheringCurse
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &destroy(permanents(Filter::Types(Types::CREATURE))),
        &modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
    ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Infusion")])
    .card();
