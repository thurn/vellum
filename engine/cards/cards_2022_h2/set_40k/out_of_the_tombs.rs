// Generated from the card store by `just card header`: notes go below the end marker.
//! Out of the Tombs {2}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, put two eon counters on this enchantment, then mill cards equal
//! to the number of eon counters on it.
//! If you would draw a card while your library has no cards in it, instead return a creature card
//! from your graveyard to the battlefield. If you can't, you lose the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LIBRARY_IS_EMPTY: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Library,
        filter: yours(),
    }),
    Comparison::Equal,
    Amount::Fixed(0),
);

static RETURN_A_CREATURE_OR_LOSE: Effect = sequence(&[
    choose(
        you(),
        cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Battlefield, Place::None),
    ),
    put_onto_battlefield(const { &onto_battlefield(those()) }),
    if_then(Condition::Not(&Condition::Did), &lose_game(you())),
]);

pub static CARD: CardDef = Printed::OutOfTheTombs
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Eon, 2),
            Effect::Mill {
                player: you(),
                count: Amount::Counters(Objects::This, CounterKind::Eon),
            },
        ])),
        Ability::replacing(&Replacement::draws(Players::You))
            .only_if(&LIBRARY_IS_EMPTY)
            .effect(&RETURN_A_CREATURE_OR_LOSE),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOMBS: &str = Card::OutOfTheTombs;
    const RECALL: &str = Card::AncestralRecall;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("two eon counters are put each upkeep and as many cards as counters milled")
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[TOMBS])
            .library(P0, &[Card::Island; 12])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.counters(TOMBS, CounterKind::Eon, 2),
                ME.has_cards(Zone::Graveyard, 2),
                advance_to(5, TurnStep::Upkeep),
                Resolve,
                ME.counters(TOMBS, CounterKind::Eon, 4),
                ME.has_cards(Zone::Graveyard, 6),
            ]),
        Scenario::new("each draw from an empty library returns one creature card")
            .interaction(&[RECALL, GIANT])
            .battlefield(P0, &[TOMBS, Card::Island])
            .hand(P0, &[RECALL])
            .library(P0, &[Card::Swamp])
            .graveyard(P0, &[BEARS, BEARS, GIANT, Card::Forest])
            .actions(&[
                ME.casts(RECALL),
                ME.targets_player(ME),
                Resolve,
                ME.picks(BEARS),
                ME.picks(GIANT),
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.controls(BEARS, 1),
                ME.controls(GIANT, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
                advance_to(1, TurnStep::End),
                ME.has_cards(Zone::Library, 0),
            ]),
        Scenario::new("a draw with no creature card left to return loses the game")
            .interaction(&[RECALL])
            .battlefield(P0, &[TOMBS, Card::Island])
            .hand(P0, &[RECALL])
            .library(P0, &[Card::Swamp])
            .graveyard(P0, &[BEARS, Card::Forest])
            .actions(&[ME.casts(RECALL), ME.targets_player(ME), Resolve, wins(THEM)]),
    ];
}
