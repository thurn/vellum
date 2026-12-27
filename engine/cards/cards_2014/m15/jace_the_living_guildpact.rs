// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace, the Living Guildpact {2}{U}{U}
//! Legendary Planeswalker — Jace, loyalty 5
//!
//! +1: Look at the top two cards of your library. Put one of them into your graveyard.
//! −3: Return another target nonland permanent to its owner's hand.
//! −8: Each player shuffles their hand and graveyard into their library. You draw seven cards.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONE_TO_GRAVEYARD: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::Graveyard,
    different: None,
};

pub static CARD: CardDef = Printed::JaceTheLivingGuildpact
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&dig_choose(
            you(),
            2,
            &ONE_TO_GRAVEYARD,
            LibraryRest::Top,
        )),
        Ability::activated(Cost::loyalty(-3))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )
                .other(),
            )
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::loyalty(-8)).effect(&sequence(&[
            shuffle_into(
                each_player(),
                Objects::CardsIn {
                    players: &each_player(),
                    zones: &[Zone::Hand, Zone::Graveyard],
                },
            ),
            draw(you(), 7),
        ])),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(0, Reference::It)]),
        Wording::of(2).says_you().joined(&[Join::Stop]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
