// Generated from the card store by `just card header`: notes go below the end marker.
//! Dredger's Insight {1}{G}
//! Enchantment
//!
//! Whenever one or more artifact and/or creature cards leave your graveyard, you gain 1 life.
//! When this enchantment enters, mill four cards. You may put an artifact, creature, or land card
//! from among the milled cards into your hand. (To mill four cards, put the top four cards of your
//! library into your graveyard.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_CREATURE: Filter = Filter::AnyOf(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
]);

const ARTIFACT_CREATURE_OR_LAND: Filter = Filter::AnyOf(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
    Filter::Types(Types::LAND),
]);

pub static CARD: CardDef = Printed::DredgersInsight
    .abilities(&[
        Ability::triggered(
            &Trigger::leaves_graveyard(Players::You, ARTIFACT_OR_CREATURE).batched(),
        )
        .effect(&gain_life(you(), 1)),
        when_enters(&sequence(&[
            mill(you(), 4),
            may_choose(
                you(),
                Objects::Matching(&those(), ARTIFACT_CREATURE_OR_LAND),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .card();
