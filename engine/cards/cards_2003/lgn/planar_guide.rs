// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Guide {W}
//! Creature — Human Cleric, 1/1
//!
//! {3}{W}, Exile this creature: Exile all creatures. At the beginning of the next end step, return
//! those cards to the battlefield under their owners' control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarGuide
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{3}{W}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .effect(&sequence(&[
            exile(permanents(Filter::Types(Types::CREATURE))),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
