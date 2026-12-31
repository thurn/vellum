// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Tome {4}
//! Artifact — Book
//!
//! {5}, {T}: Reveal the top three cards of your library. Target opponent chooses one of those
//! cards. Put that card into your graveyard, then draw two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranTome
    .abilities(
        &[Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(top_of_library(&Players::You, 3)),
                choose(
                    target_player(),
                    Objects::RevealedBy(&Players::You),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Graveyard, Place::None),
                ),
                Effect::PutIntoGraveyard(those()),
                draw(you(), 2),
            ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOME: &str = Card::ThranTome;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Thran Tome: the opponent is asked to choose")
            .battlefield(
                P0,
                &[
                    TOME,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(
                P0,
                &[Card::Swamp, Card::Forest, Card::Plains, Card::Mountain],
            )
            .actions(&[ME.activates(TOME, 0), Resolve]),
        // A third player makes the ability's target a choice the script answers.
        Scenario::new("Thran Tome: the opponent chooses one of the three revealed cards")
            .seats(3)
            .battlefield(
                P0,
                &[
                    TOME,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(
                P0,
                &[Card::Swamp, Card::Forest, Card::Plains, Card::Mountain],
            )
            .actions(&[
                ME.activates(TOME, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(Card::Forest),
                ME.has(Zone::Graveyard, Card::Forest, 1),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
