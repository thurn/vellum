// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian Sunmare {3}{W}{W}
//! Creature — Horse Mount, 5/5
//!
//! Ward {2}
//! Whenever this creature attacks while saddled, search your library for a nonland permanent card
//! with mana value 3 or less, put it onto the battlefield, then shuffle.
//! Saddle 4
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianSunmare
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::All(&[
                        Filter::Not(&Filter::Types(Types::LAND)),
                        mana_value_at_most(3),
                    ]),
                ]),
                Found::OntoBattlefield,
            )),
        Ability::saddle(4),
    ])
    .card();
