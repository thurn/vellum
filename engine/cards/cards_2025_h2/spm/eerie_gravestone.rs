// Generated from the card store by `just card header`: notes go below the end marker.
//! Eerie Gravestone {2}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! {1}{B}, Sacrifice this artifact: Mill four cards. You may put a creature card from among them
//! into your hand. (To mill four cards, put the top four cards of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EerieGravestone
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::SACRIFICE])).effect(&sequence(&[
            mill(you(), 4),
            may_choose(
                you(),
                Objects::Matching(&those(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
