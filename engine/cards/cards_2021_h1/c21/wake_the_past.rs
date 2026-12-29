// Generated from the card store by `just card header`: notes go below the end marker.
//! Wake the Past {5}{R}{W}
//! Sorcery
//!
//! Return all artifact cards from your graveyard to the battlefield. They gain haste until end of
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakeThePast
    .abilities(&[Ability::spell().effect(&sequence(&[
        return_to_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::Types(Types::ARTIFACT),
        )),
        modify(
            those(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

