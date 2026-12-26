// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumbering Battlement {4}{W}
//! Creature — Beast, 4/5
//!
//! Vigilance
//! When this creature enters, exile any number of other nontoken creatures you control until it
//! leaves the battlefield.
//! This creature gets +2/+2 for each card exiled with it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED_TWICE: Amount = Amount::Times(2, &Amount::Count(&Objects::ExiledWithThis));

pub static CARD: CardDef = Printed::LumberingBattlement
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&sequence(&[
            choose_any_number(
                you(),
                Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Token),
                    yours(),
                ]))),
                Prompt::new(Purpose::Choose),
            ),
            exile_until_this_leaves(those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(&EXILED_TWICE, &EXILED_TWICE)],
        }),
    ])
    .card();
