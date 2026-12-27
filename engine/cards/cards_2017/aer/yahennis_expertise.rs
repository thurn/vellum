// Generated from the card store by `just card header`: notes go below the end marker.
//! Yahenni's Expertise {2}{B}{B}
//! Sorcery
//!
//! All creatures get -3/-3 until end of turn.
//! You may cast a spell with mana value 3 or less from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YahennisExpertise
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ),
        may_cast_free(you(), cards_in(Zone::Hand, &you(), mana_value_at_most(3))),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
