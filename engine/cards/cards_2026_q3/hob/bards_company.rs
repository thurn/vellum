// Generated from the card store by `just card header`: notes go below the end marker.
//! Bard's Company {2}{W}{U}
//! Creature — Human Citizen, 2/3
//!
//! You may cast this spell as though it had flash if you control a Human.
//! Other creatures you control get +1/+1.
//! Whenever this creature enters or attacks, recruit. (Draw a card, then discard a card. If you
//! discarded a nonland card, create a 1/1 white Human Soldier creature token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HUMAN_SOLDIER, recruit};

pub static CARD: CardDef = Printed::BardsCompany
    .flash_if(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Human),
            Filter::Whose(&Players::You),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        when_enters(&recruit()),
        whenever_attacks(&recruit()).in_paragraph_before(),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
