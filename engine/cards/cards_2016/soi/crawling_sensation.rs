// Generated from the card store by `just card header`: notes go below the end marker.
//! Crawling Sensation {2}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, you may mill two cards. (You may put the top two cards of your
//! library into your graveyard.)
//! Whenever one or more land cards are put into your graveyard from anywhere for the first time
//! each turn, create a 1/1 green Insect creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSECT: CardDef = Token::InsectToken.card();

const LAND_CARDS_BURIED: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard { from: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Not(&Filter::Token),
    ])),
)
.whose(Players::You)
.batched();

pub static CARD: CardDef = Printed::CrawlingSensation
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &mill(you(), 2))),
        Ability::triggered(&LAND_CARDS_BURIED)
            .effect(&create_tokens(you(), &INSECT, 1))
            .first_time_each_turn(),
    ])
    .card()
    .creating(&[&INSECT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SENSATION: &str = Card::CrawlingSensation;
    const ORB: &str = Card::ZuranOrb;
    const INSECT_TOKEN: &str = "Insect Token";
    const ARBOR: &str = Card::DryadArbor;

    const MILLING: Scenario = Scenario::setup()
        .interaction(&[ORB])
        .battlefield(P0, &[SENSATION, ORB, Card::Swamp])
        .library(P0, &[Card::Swamp; 8])
        .library(P1, &[Card::Swamp; 8]);

    pub const SCENARIOS: &[Scenario] = &[
        MILLING
            .titled("Two milled lands make one Insect and a later land makes none")
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                Resolve,
                ME.controls(INSECT_TOKEN, 1),
                ME.activates(ORB, 0),
                stack(1),
                Resolve,
                ME.controls(INSECT_TOKEN, 1),
            ]),
        // Dryad Arbor's death is silenced, but the Forest still arrives for the first time.
        Scenario::new("A silenced land death does not hide the other land of the batch")
            .battlefield(
                P0,
                &[
                    SENSATION,
                    ARBOR,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Card::Hushbringer])
            .hand(P0, &[Card::Armageddon])
            .interaction(&[ARBOR, Card::Hushbringer, Card::Armageddon])
            .actions(&[
                ME.casts(Card::Armageddon),
                Resolve,
                Resolve,
                ME.controls(INSECT_TOKEN, 1),
            ]),
        Scenario::new("A land put there before the Sensation entered was the first time")
            .battlefield(
                P0,
                &[ORB, Card::Forest, Card::Forest, Card::Forest, Card::Swamp],
            )
            .hand(P0, &[SENSATION])
            .interaction(&[ORB])
            .actions(&[
                ME.activates(ORB, 0),
                ME.picks(Card::Swamp),
                Resolve,
                ME.casts(SENSATION),
                Resolve,
                ME.activates(ORB, 0),
                stack(1),
                Resolve,
                ME.controls(INSECT_TOKEN, 0),
            ]),
    ];
}
