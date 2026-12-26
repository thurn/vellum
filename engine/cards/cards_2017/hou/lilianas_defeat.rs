// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Defeat {B}
//! Sorcery
//!
//! Destroy target black creature or black planeswalker. If that permanent was a Liliana
//! planeswalker, her controller loses 3 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLACK: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
    Filter::Colors(Colors::BLACK),
]);

pub static CARD: CardDef = Printed::LilianasDefeat
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, BLACK))
        .effect(&if_else(
            Condition::Is(
                target(),
                Filter::All(&[
                    Filter::Subtype(Subtype::Liliana),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ),
            &sequence(&[destroy(target()), lose_life(controller_of(target()), 3)]),
            &destroy(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card();
