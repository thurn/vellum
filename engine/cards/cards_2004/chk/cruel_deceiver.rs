// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Deceiver {1}{B}
//! Creature — Spirit, 2/1
//!
//! {1}: Look at the top card of your library.
//! {2}: Reveal the top card of your library. If it's a land card, this creature gains "Whenever
//! this creature deals damage to a creature, destroy that creature" until end of turn. Activate
//! only once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::CruelDeceiver
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .effect(&look_at(you(), top_of_library(&you(), 1))),
        Ability::activated(Cost::mana(mana("{2}")))
            .once_each_turn()
            .effect(&sequence(&[
                reveal(top_of_library(&you(), 1)),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::LAND)),
                    &modify(this(), &[Modification::grant(0)], Duration::EndOfTurn),
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::It),
        (1, Reference::Name),
        (2, Reference::Name),
        (3, Reference::That(ReferenceNoun::Creature)),
    ])])
    .grants(&[Ability::triggered(&Trigger::deals_damage(
        Subject::This,
        Dealing::Any,
        DealtTo::Permanent(&creature()),
    ))
    .effect(&destroy(that_card()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
