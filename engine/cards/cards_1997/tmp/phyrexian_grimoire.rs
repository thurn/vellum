// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Grimoire {3}
//! Artifact — Book
//!
//! {4}, {T}: Target opponent chooses one of the top two cards of your graveyard. Exile that card
//! and put the other one into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianGrimoire
    .abilities(
        &[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose(
                    target_player(),
                    Objects::TopOfYourGraveyard(2),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::Hand),
                ),
                exile(those()),
                // Of the top two, the one still there: a graveyard of one card has none left.
                return_to_hand(Objects::TopOfYourGraveyard(1)),
            ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GRIMOIRE: &str = Card::PhyrexianGrimoire;
    const BOARD: &[&str] = &[
        GRIMOIRE,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Phyrexian Grimoire: the opponent is asked to choose")
            .battlefield(P0, BOARD)
            .graveyard(P0, &[Card::Swamp, Card::Forest, Card::Plains])
            .actions(&[ME.activates(GRIMOIRE, 0), ME.passes(), THEM.passes()]),
        Scenario::new("Phyrexian Grimoire: the opponent chooses among the top two of four cards")
            .battlefield(P0, BOARD)
            .graveyard(
                P0,
                &[Card::Swamp, Card::Forest, Card::Plains, Card::Mountain],
            )
            .actions(&[
                ME.activates(GRIMOIRE, 0),
                Resolve,
                THEM.picks(Card::Swamp),
                ME.has(Zone::Exile, Card::Swamp, 1),
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.has(Zone::Graveyard, Card::Plains, 1),
                ME.has(Zone::Graveyard, Card::Mountain, 1),
            ]),
        Scenario::new("Phyrexian Grimoire: the lower of two cards is exiled")
            .battlefield(P0, BOARD)
            .graveyard(P0, &[Card::Swamp, Card::Forest])
            .actions(&[
                ME.activates(GRIMOIRE, 0),
                Resolve,
                THEM.picks(Card::Forest),
                ME.has(Zone::Exile, Card::Forest, 1),
                ME.has(Zone::Hand, Card::Swamp, 1),
            ]),
        // The ruling: "If there is only one card in your graveyard, it is exiled".
        Scenario::new("Phyrexian Grimoire: a lone card is exiled and none returns")
            .battlefield(P0, BOARD)
            .graveyard(P0, &[Card::Swamp])
            .actions(&[
                ME.activates(GRIMOIRE, 0),
                Resolve,
                ME.has(Zone::Exile, Card::Swamp, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
