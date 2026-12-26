// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruesome Menagerie {3}{B}{B}
//! Sorcery
//!
//! Choose a creature card with mana value 1 in your graveyard, then do the same for creature cards
//! with mana value 2 and 3. Return those cards to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

macro_rules! of_mana_value {
    ($n:literal) => {
        Filter::All(&[Filter::Types(Types::CREATURE), mana_value_is($n)])
    };
}

const EACH_MANA_VALUE: Filter =
    Filter::AnyOf(&[of_mana_value!(1), of_mana_value!(2), of_mana_value!(3)]);

pub static CARD: CardDef = Printed::GruesomeMenagerie
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_one_of_each(
            you(),
            matching(
                &cards_in(Zone::Graveyard, &Players::You, Filter::Any),
                EACH_MANA_VALUE,
            ),
            Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
        ),
        return_to_battlefield(those()),
    ]))])
    .card();
