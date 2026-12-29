// Generated from the card store by `just card header`: notes go below the end marker.
//! End-Blaze Epiphany {X}{R}
//! Instant
//!
//! End-Blaze Epiphany deals X damage to target creature. When that creature dies this turn, exile a
//! number of cards from the top of your library equal to its power, then choose a card exiled this
//! way. Until the end of your next turn, you may play that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const LAST_POWER: Amount = Amount::Power(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::EndBlazeEpiphany
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::X,
                },
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Dies, Subject::Carried(creature()))
                .until(Duration::EndOfTurn),
        )
        .effect(&sequence(&[
            exile(top_of_library_amount(&you(), &LAST_POWER)),
            choose_cards_among(you(), Objects::ExiledThisWay, 1),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EPIPHANY: &str = Card::EndBlazeEpiphany;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("delayed death exiles by last power and allows playing a chosen land")
                .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
                .battlefield(P1, &[BEARS])
                .hand(P0, &[EPIPHANY])
                .library(P0, &[Card::Forest, Card::Plains, Card::Swamp])
                .actions(&[
                    ME.casts(EPIPHANY),
                    ME.answers(DecisionKind::X, Pick::Number { n: 2 }),
                    ME.picks(Card::Forest),
                    ME.has(Zone::Exile, Card::Forest, 1),
                    ME.has(Zone::Exile, Card::Plains, 1),
                    ME.has(Zone::Library, Card::Swamp, 1),
                    THEM.has(Zone::Graveyard, BEARS, 1),
                    ME.plays(Card::Forest),
                    ME.controls(Card::Forest, 1),
                ]),
        ];
}
