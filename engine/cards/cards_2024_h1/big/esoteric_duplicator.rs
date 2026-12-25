// Generated from the card store by `just card header`: notes go below the end marker.
//! Esoteric Duplicator {2}{U}
//! Artifact — Clue
//!
//! Whenever you sacrifice this artifact or another artifact, you may pay {2}. If you do, at the
//! beginning of the next end step, create a token that's a copy of that artifact.
//! {2}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EsotericDuplicator
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::ThisOr(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(Condition::Did, &delay_with(2, Objects::TriggeredOn)),
        ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&create_copy(you(), carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DUPLICATOR: &str = Card::EsotericDuplicator;
    const STEEL: &str = Card::SculptingSteel;
    const CRYPT: &str = Card::TormodsCrypt;
    const CLUE: &str = "Clue Token";
    const FOUR_LANDS: &[&str] = &[
        DUPLICATOR,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
    ];
    const FIVE_LANDS: &[&str] = &[
        DUPLICATOR,
        Card::Plains,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Esoteric Duplicator copies itself after its own ability sacrifices it")
            .battlefield(P0, FOUR_LANDS)
            .library(P0, &[Card::Island; 2])
            .actions(&[
                ME.activates(DUPLICATOR, 1),
                stack(2),
                Resolve,
                ME.yes(),
                ME.tapped(Card::Island, 4),
                Resolve,
                ME.controls(DUPLICATOR, 0),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(DUPLICATOR, 1),
                ME.has(Zone::Graveyard, DUPLICATOR, 1),
            ]),
        Scenario::new("Esoteric Duplicator makes no token when its controller does not pay")
            .battlefield(P0, FOUR_LANDS)
            .library(P0, &[Card::Island; 2])
            .actions(&[
                ME.activates(DUPLICATOR, 1),
                Resolve,
                ME.no(),
                Resolve,
                advance_to(1, TurnStep::End),
                stack(0),
                ME.controls(DUPLICATOR, 0),
            ]),
        // The sacrificed Sculpting Steel was a Tormod's Crypt on the battlefield, so the token
        // is one too, and not a Sculpting Steel (CR 707.2).
        Scenario::new("Esoteric Duplicator copies what a sacrificed copy was")
            .interaction(&[STEEL, CRYPT])
            .battlefield(P0, FIVE_LANDS)
            .permanents(P0, &[Permanent::new(CRYPT).tapped()])
            .hand(P0, &[STEEL])
            .actions(&[
                ME.casts(STEEL),
                Resolve,
                ME.picks_up_to(CRYPT),
                ME.controls(CRYPT, 2),
                ME.activates(CRYPT, 0),
                ME.targets_player(THEM),
                ME.has(Zone::Graveyard, STEEL, 1),
                Resolve,
                ME.yes(),
                Resolve,
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(CRYPT, 2),
                ME.controls(STEEL, 0),
            ]),
        Scenario::new("Esoteric Duplicator copies a sacrificed Clue token")
            .interaction(&[Card::ThrabenInspector])
            .battlefield(P0, FIVE_LANDS)
            .hand(P0, &[Card::ThrabenInspector])
            .library(P0, &[Card::Island; 2])
            .actions(&[
                ME.casts(Card::ThrabenInspector),
                Resolve,
                Resolve,
                ME.activates(CLUE, 0),
                ME.controls(CLUE, 0),
                Resolve,
                ME.yes(),
                Resolve,
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(CLUE, 1),
            ]),
    ];
}
