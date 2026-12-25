// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathedral Acolyte {1}{G}
//! Creature — Human Cleric, 1/2
//!
//! Each creature you control with a counter on it has ward {1}. (Whenever it becomes the target of
//! a spell or ability an opponent controls, counter it unless that player pays {1}.)
//! {T}: Put a +1/+1 counter on target creature that entered this turn.
// End of the generated card header.
// Provisional (unread d66fd9a0a41d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CathedralAcolyte
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::EnteredThisTurn]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();
