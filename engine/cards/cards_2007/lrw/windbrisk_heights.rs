// Generated from the card store by `just card header`: notes go below the end marker.
//! Windbrisk Heights
//! Land
//!
//! Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face
//! down, then put the rest on the bottom in a random order.)
//! This land enters tapped.
//! {T}: Add {W}.
//! {W}, {T}: You may play the exiled card without paying its mana cost if you attacked with three
//! or more creatures this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKED_WITH_THREE: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::CreaturesAttacked, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::WindbriskHeights
    .abilities(&[
        Ability::hideaway(4),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP])).effect(&if_then(
            ATTACKED_WITH_THREE,
            &may_play_free(you(), Objects::ExiledWithThis),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Windbrisk Heights under Elesh Norn plays both cards its two hideaways exiled",
    )
    .interaction(&[
        Card::AuriokChampion,
        Card::AuriokGlaivemaster,
        Card::EleshNornMotherOfMachines,
        Card::LlanowarElves,
    ])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(
        P0,
        &[
            "Plains",
            "Auriok Glaivemaster",
            "Auriok Glaivemaster",
            "Elesh Norn, Mother of Machines",
        ],
    )
    .hand(P0, &["Windbrisk Heights"])
    .library(
        P0,
        &[
            "Auriok Champion",
            "Auriok Champion",
            "Auriok Champion",
            "Auriok Champion",
            "Llanowar Elves",
            "Llanowar Elves",
            "Llanowar Elves",
            "Llanowar Elves",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
        ],
    )
    .library(
        P1,
        &[
            "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
            "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
            "Island", "Island", "Island", "Island",
        ],
    )
    .actions(&[
        Action::PlayLand {
            player: P0,
            card: "Windbrisk Heights",
        },
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::choose(P0, DecisionKind::Attacker, "Auriok Glaivemaster"),
        Action::choose(P0, DecisionKind::Attacker, "Auriok Glaivemaster"),
        Action::choose(P0, DecisionKind::Attacker, "Elesh Norn, Mother of Machines"),
        Action::pass(P0),
        Action::activate(P0, "Windbrisk Heights", 3),
        Action::answer(
            P0,
            DecisionKind::CastOffer,
            Pick::Cast {
                card: "Llanowar Elves",
                face: FaceIx::FRONT,
                costs: Castings::NONE,
            },
        ),
        Action::answer(
            P0,
            DecisionKind::CastOffer,
            Pick::Cast {
                card: "Auriok Champion",
                face: FaceIx::FRONT,
                costs: Castings::NONE,
            },
        ),
        Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::EndOfCombat,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: "Llanowar Elves",
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: "Auriok Champion",
            count: 1,
        }),
        Action::assert(Assertion::Life {
            player: P0,
            life: 22,
        }),
        Action::assert(Assertion::Tapped {
            player: P0,
            card: "Windbrisk Heights",
            count: 1,
        }),
    ])];
}
