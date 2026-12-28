// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Perfection {4}{U}
//! Sorcery
//!
//! Each opponent reveals cards from the top of their library until they reveal a creature card.
//! Assimilate one of the creature cards revealed this way. Then each opponent puts the other cards
//! they revealed this way on the bottom of their library in a random order. (To assimilate a card,
//! put it onto the battlefield under your control with a +1/+1 counter. It's a Borg artifact
//! creature and loses all other creature types.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED_CREATURES: Objects = matching(
    &Objects::RevealedBy(&Players::EachOpponent),
    Filter::Types(Types::CREATURE),
);

pub static CARD: CardDef = Printed::GiftOfPerfection
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_opponent(),
            &reveal_until(that_player(), Filter::Types(Types::CREATURE)),
        ),
        choose(
            you(),
            REVEALED_CREATURES,
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        assimilate(those()),
        // The assimilated card has left its library, so it is not among these.
        put_into_library(
            Objects::RevealedBy(&Players::EachOpponent),
            LibraryPosition::BottomRandom,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIFT: &str = Card::GiftOfPerfection;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("With no creature card revealed nothing is assimilated")
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[GIFT])
                .library(P1, &[Card::Forest, Card::Swamp])
                .actions(&[
                    ME.casts(GIFT),
                    Resolve,
                    THEM.has(Zone::Battlefield, Card::Forest, 0),
                    THEM.has(Zone::Battlefield, Card::Swamp, 0),
                    THEM.has_cards(Zone::Library, 2),
                ]),
        ];
}
