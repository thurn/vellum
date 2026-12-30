// Generated from the card store by `just card header`: notes go below the end marker.
//! Scholar of New Horizons {1}{W}
//! Creature — Human Scout, 1/1
//!
//! This creature enters with a +1/+1 counter on it.
//! {T}, Remove a counter from a permanent you control: Search your library for a Plains card and
//! reveal it. If an opponent controls more lands than you, you may put that card onto the
//! battlefield tapped. If you don't put the card onto the battlefield, put it into your hand. Then
//! shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));

static OPPONENT_HAS_MORE_LANDS: Condition = Condition::Compare(
    Amount::Most(Players::EachOpponent, &YOUR_LANDS),
    Comparison::MoreThan,
    YOUR_LANDS,
);

pub static CARD: CardDef = Printed::ScholarOfNewHorizons
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_any_counter_from(Filter::Any),
        ]))
        .effect(&search(
            you(),
            Filter::Subtype(Subtype::Plains),
            Found::MayEnterTappedIfElseHand(&OPPONENT_HAS_MORE_LANDS),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCHOLAR: &str = Card::ScholarOfNewHorizons;

    /// Either permanent can give the counter.
    const READY: &[Permanent] = &[
        Permanent::new(SCHOLAR).counters(CounterKind::PlusOne, 1),
        Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 1),
    ];

    /// The Scholar can tap at once, and the library holds a Plains.
    const fn searches(title: &'static str) -> Scenario {
        Scenario::new(title)
            .permanents(P0, READY)
            .library(P0, &[Card::Island, Card::Plains, Card::Island])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The lands are compared as the ability resolves.
        searches("an opponent with more lands lets the Plains enter tapped")
            .battlefield(P1, &[Card::Forest])
            .actions(&[
                ME.activates(SCHOLAR, 1),
                ME.chooses(DecisionKind::ChooseObject, Prop::Vanilla),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.yes(),
                ME.tapped(Card::Plains, 1),
            ]),
        searches("the Plains may go to the hand instead")
            .battlefield(P1, &[Card::Forest])
            .actions(&[
                ME.activates(SCHOLAR, 1),
                ME.chooses(DecisionKind::ChooseObject, Prop::Vanilla),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.no(),
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
        // One of two opponents has more lands.
        searches("with three players any one opponent's lands count")
            .seats(3)
            .battlefield(P0, &[Card::Island])
            .battlefield(P1, &[Card::Forest])
            .battlefield(P2, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.activates(SCHOLAR, 1),
                ME.chooses(DecisionKind::ChooseObject, Prop::Vanilla),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.yes(),
                ME.tapped(Card::Plains, 1),
            ]),
        searches("with as many lands as each opponent the Plains goes to the hand")
            .battlefield(P0, &[Card::Island])
            .battlefield(P1, &[Card::Forest])
            .actions(&[
                ME.activates(SCHOLAR, 1),
                ME.chooses(DecisionKind::ChooseObject, Prop::Vanilla),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.controls(Card::Plains, 0),
            ]),
        Scenario::new("the Scholar's own counter pays when it is the only one")
            .permanents(
                P0,
                &[Permanent::new(SCHOLAR).counters(CounterKind::PlusOne, 1)],
            )
            .library(P0, &[Card::Island, Card::Plains, Card::Island])
            .battlefield(P1, &[Card::Forest])
            .actions(&[
                ME.activates(SCHOLAR, 1),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.yes(),
            ]),
    ];
}
