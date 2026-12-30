// Generated from the card store by `just card header`: notes go below the end marker.
//! Bag of Devouring {B}
//! Artifact
//!
//! Whenever you sacrifice another nontoken artifact or creature, exile it.
//! {2}, {T}, Sacrifice another artifact or creature: Draw a card.
//! {3}, {T}, Sacrifice this artifact: Roll a d10. Return up to X cards from among cards exiled with
//! this artifact to their owners' hands, where X is the result.
// End of the generated card header.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Not(&Filter::Token)]),
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
    ])),
);

pub static CARD: CardDef = Printed::BagOfDevouring
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&exile(that_card())),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ])),
            ],
        ))
        .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
