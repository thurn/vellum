// Generated from the card store by `just card header`: notes go below the end marker.
//! Eladamri, Korvecdal {1}{G}{G}
//! Legendary Creature — Elf Warrior, 3/3
//!
//! You may look at the top card of your library any time.
//! You may cast creature spells from the top of your library.
//! {G}, {T}, Tap two untapped creatures you control: Reveal a card from your hand or the top card
//! of your library. If you reveal a creature card this way, put it onto the battlefield. Activate
//! only during your turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A card from your hand or the top card of your library".
const HAND_OR_TOP: Objects = Objects::And(
    &cards_in(Zone::Hand, &Players::You, Filter::Any),
    &top_of_library(&Players::You, 1),
);

const PUT_IT: PutOnto = onto_battlefield(those());

pub static CARD: CardDef = Printed::EladamriKorvecdal
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: creature(),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(
            mana("{G}"),
            &[CostPart::TAP, CostPart::tap_n(creature(), 2)],
        ))
        .effect(&sequence(&[
            choose(you(), HAND_OR_TOP, Prompt::new(Purpose::Choose).most(1)),
            reveal(those()),
            if_then(
                Condition::Is(those(), creature()),
                &put_onto_battlefield(&PUT_IT),
            ),
        ]))
        .during_your_turn(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Eladamri puts no noncreature card from the top of the library onto the battlefield",
    )
    .interaction(&[Card::Memnite, Card::Ornithopter, Card::Taiga])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(
        P0,
        &[
            Card::EladamriKorvecdal,
            Card::Memnite,
            Card::Ornithopter,
            Card::Forest,
        ],
    )
    .library(
        P0,
        &[
            Card::Taiga,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::activate(P0, Card::EladamriKorvecdal, 2),
        Action::choose(P0, DecisionKind::ChooseObject, Card::Memnite),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Tapped {
            player: P0,
            card: Card::Forest,
            count: 1,
        }),
        Action::assert(Assertion::Tapped {
            player: P1,
            card: Card::Forest,
            count: 0,
        }),
        Action::assert(Assertion::Tapped {
            player: P0,
            card: Card::EladamriKorvecdal,
            count: 1,
        }),
        Action::assert(Assertion::Tapped {
            player: P1,
            card: Card::EladamriKorvecdal,
            count: 0,
        }),
        Action::assert(Assertion::Tapped {
            player: P0,
            card: Card::Memnite,
            count: 1,
        }),
        Action::assert(Assertion::Tapped {
            player: P1,
            card: Card::Memnite,
            count: 0,
        }),
        Action::assert(Assertion::Tapped {
            player: P0,
            card: Card::Ornithopter,
            count: 1,
        }),
        Action::assert(Assertion::Tapped {
            player: P1,
            card: Card::Ornithopter,
            count: 0,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::Taiga,
            count: 0,
        }),
    ])];
}
