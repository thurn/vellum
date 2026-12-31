// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace, Architect of Thought {2}{U}{U}
//! Legendary Planeswalker — Jace, loyalty 4
//!
//! +1: Until your next turn, whenever a creature an opponent controls attacks, it gets -1/-0 until
//! end of turn.
//! −2: Reveal the top three cards of your library. An opponent separates those cards into two
//! piles. Put one pile into your hand and the other on the bottom of your library in any order.
//! −8: For each player, search that player's library for a nonland card and exile it, then that
//! player shuffles. You may cast those cards without paying their mana costs.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENT_CREATURE_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
)
.until(Duration::UntilYourNextTurn);

static SEARCH_NONLAND: Effect = Effect::SearchZones {
    searcher: Players::You,
    owner: &Players::ThatPlayer,
    zones: &[Zone::Library],
    filter: Filter::Not(&Filter::Types(Types::LAND)),
    count: Amount::Fixed(1),
    found: Found::Exile,
    either: false,
};

pub static CARD: CardDef = Printed::JaceArchitectOfThought
    .abilities(&[
        Ability::loyalty(1).effect(&grant_trigger(3)),
        Ability::loyalty(-2).effect(&dig_looking(
            you(),
            Amount::Fixed(3),
            Taken::OpponentSeparatesPiles,
            LibraryRest::Bottom(LibraryOrder::Any),
        )),
        Ability::loyalty(-8).effect(&sequence(&[
            for_each_player(Players::EachPlayer, &SEARCH_NONLAND),
            may_cast_free(you(), Objects::ExiledThisWay),
        ])),
        Ability::triggered(&OPPONENT_CREATURE_ATTACKS).effect(&modify(
            Objects::TriggeredOn,
            &[Modification::ModifyPt(-1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Jace's +1 still weakens an attacker after Dreadbore destroys Jace")
                .interaction(&[Card::Dreadbore, Card::SilvercoatLion])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(P0, &[Card::JaceArchitectOfThought])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::Mountain, Card::Swamp, Card::SilvercoatLion])
                .hand(P1, &[Card::Dreadbore])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::activate(P0, Card::JaceArchitectOfThought, 0),
                    Action::cast(P1, Card::Dreadbore),
                    Action::choose(P1, DecisionKind::Target, Card::JaceArchitectOfThought),
                    Action::pass(P1),
                    Action::choose(P1, DecisionKind::Attacker, Card::SilvercoatLion),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::EndOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 19,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::JaceArchitectOfThought,
                        count: 0,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: Card::SilvercoatLion,
                        token: false,
                        power: 1,
                        toughness: 2,
                    }),
                ]),
        ];
}
