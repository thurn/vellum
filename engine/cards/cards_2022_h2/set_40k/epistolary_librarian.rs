// Generated from the card store by `just card header`: notes go below the end marker.
//! Epistolary Librarian {2}{W}{U}
//! Creature — Astartes Wizard, 3/4
//!
//! Veil of Time — Whenever this creature attacks, you may cast a spell with mana value X or less
//! from your hand without paying its mana cost, where X is the number of attacking creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpistolaryLibrarian
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&may_cast_free(
            you(),
            cards_in(
                Zone::Hand,
                &you(),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Attacking,
                    ])))),
                ),
            ),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Veil of Time")])
    .card();
