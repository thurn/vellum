// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashiok, Wicked Manipulator {3}{B}{B}
//! Legendary Planeswalker — Ashiok, loyalty 5
//!
//! If you would pay life while your library has at least that many cards in it, exile that many
//! cards from the top of your library instead.
//! +1: Look at the top two cards of your library. Exile one of them and put the other into your
//! hand.
//! −2: Create two 1/1 black Nightmare creature tokens with "At the beginning of combat on your
//! turn, if a card was put into exile this turn, put a +1/+1 counter on this token."
//! −7: Target player exiles the top X cards of their library, where X is the total mana value of
//! cards you own in exile.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static NIGHTMARE: CardDef = Token::NightmareToken
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::EachPlayer,
                    Tally::CardsPutIntoExile,
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

/// "Exile one of them": of a library with one card left, that card is exiled, and there is no
/// other to put into your hand.
const EXILE_ONE: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::Exile,
    different: None,
};

/// "Cards you own in exile".
const YOURS_IN_EXILE: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::Owned(&Players::You),
};

pub static CARD: CardDef = Printed::AshiokWickedManipulator
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PayLifeFromLibrary,
            when: When::AsUsual,
        }),
        Ability::loyalty(1).effect(&dig_looking(
            you(),
            Amount::Fixed(2),
            Taken::ChooseThen(&EXILE_ONE, &Choose::into_hand(1)),
            LibraryRest::Bottom(LibraryOrder::Any),
        )),
        Ability::loyalty(-2).effect(&create_tokens(you(), &NIGHTMARE, 2)),
        Ability::loyalty(-7)
            .target(&TargetSpec::player())
            .effect(&exile(Objects::LibraryTop {
                players: &Players::Target(SpecIx::new(0)),
                count: &Amount::ManaValue(YOURS_IN_EXILE),
            })),
    ])
    .card()
    .creating(&[&NIGHTMARE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASHIOK: &str = Card::AshiokWickedManipulator;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ashiok's +1 exiles one of two cards and puts the other into the hand")
            .battlefield(P0, &[ASHIOK])
            .library(P0, &[Prop::Vanilla, Card::Plains, Card::Swamp])
            .actions(&[
                ME.activates(ASHIOK, 1),
                Resolve,
                ME.picks(Prop::Vanilla),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.library_top(&[Card::Swamp]),
                ME.has_loyalty(ASHIOK, 6),
            ]),
        // A creature for {1}{G} and a land total 2. The opponent's exiled card and the card in the
        // graveyard count for nothing.
        Scenario::new("Ashiok's −7 counts the mana value of its controller's cards in exile")
            .permanents(
                P0,
                &[Permanent::new(ASHIOK).counters(CounterKind::Loyalty, 8)],
            )
            .exile(P0, &[Prop::GreenCreature, Card::Island])
            .graveyard(P0, &[Prop::GreenCreature])
            .exile(P1, &[Prop::GreenCreature])
            .library(P1, &[Card::Island; 6])
            .actions(&[
                ME.activates(ASHIOK, 3),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Exile, Card::Island, 2),
                THEM.has_cards(Zone::Library, 4),
            ]),
    ];
}
