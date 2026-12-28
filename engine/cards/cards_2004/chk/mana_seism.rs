// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Seism {1}{R}
//! Sorcery
//!
//! Sacrifice any number of lands, then add that much {C}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaSeism
    .abilities(&[Ability::spell().effect(&sequence(&[
        sequence(&[
            choose_any_number(
                you(),
                cards_in(Zone::Battlefield, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Sacrifice),
            ),
            sacrifice(those()),
        ]),
        add_mana_of_kind(you(), ManaColor::Colorless, Amount::ThatMany),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
