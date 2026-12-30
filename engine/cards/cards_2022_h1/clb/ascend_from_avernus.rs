// Generated from the card store by `just card header`: notes go below the end marker.
//! Ascend from Avernus {X}{W}{W}{W}
//! Sorcery
//!
//! Return all creature and planeswalker cards with mana value X or less from your graveyard to the
//! battlefield. Exile Ascend from Avernus.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AscendFromAvernus
    .abilities(&[Ability::spell().effect(&sequence(&[
        return_to_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
                mana_value_at_most_x(),
            ]),
        )),
        exile(this()),
    ]))])
    .card();
