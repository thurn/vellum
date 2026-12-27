// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavalry Master {2}{W}{W}
//! Creature — Human Knight, 3/3
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! Other creatures you control with flanking have flanking. (Each instance of flanking triggers
//! separately.)
// End of the generated card header.
// Provisional (unread 1bf68b23809e, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavalryMaster
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::FLANKING),
            ]))),
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::FLANKING),
                Modification::grant(0),
            ],
        }),
        Ability::flanking(),
    ])
    .grants(&[Ability::flanking()])
    .card();
