// Generated from the card store by `just card header`: notes go below the end marker.
//! The Lady of Otaria {3}{R}{G}
//! Legendary Creature — Avatar, 5/5
//!
//! You may tap three untapped Dwarves you control rather than pay this spell's mana cost.
//! At the beginning of each end step, if a land you controlled was put into a graveyard from the
//! battlefield this turn, reveal the top four cards of your library. You may put any number of
//! Dwarf cards from among them into your hand. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::TheLadyOfOtaria
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Dwarf),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(3),
            },
        )],
    }])
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::ZoneMoves(ZoneMoves::died(&Filter::Types(Types::LAND))),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&dig_looking(
                you(),
                Amount::Fixed(4),
                Taken::ChooseRevealed(&Choose {
                    count: u8::MAX,
                    up_to: true,
                    filter: Filter::Subtype(Subtype::Dwarf),
                    to: PutTo::Hand { reveal: false },
                    different: None,
                }),
                LibraryRest::Bottom(LibraryOrder::Random),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LADY: &str = Card::TheLadyOfOtaria;
    /// A Dwarf.
    const TRADER: &str = Card::DwarvenTrader;
    const STRIP_MINE: &str = Card::StripMine;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Three Dwarves are tapped rather than The Lady of Otaria's mana cost paid")
            .interaction(&[TRADER])
            .battlefield(P0, &[TRADER; 3])
            .hand(P0, &[LADY])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: LADY,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.tapped(TRADER, 3),
                Resolve,
                ME.controls(LADY, 1),
            ]),
        Scenario::new("The Lady of Otaria reveals four cards when your land died on their turn")
            .interaction(&[TRADER, STRIP_MINE])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[LADY, Card::Island])
            .battlefield(P1, &[STRIP_MINE])
            .library(
                P0,
                &[TRADER, Card::Forest, TRADER, Card::Forest, Card::Swamp],
            )
            .library(P1, &[Card::Island; 3])
            .actions(&[
                THEM.activates(STRIP_MINE, 1),
                THEM.targets(Card::Island),
                Resolve,
                advance_to(2, TurnStep::End),
                Resolve,
                ME.picks_up_to(TRADER),
                ME.picks_up_to(TRADER),
                ME.has(Zone::Hand, TRADER, 2),
            ]),
        Scenario::new("The Lady of Otaria ignores an opponent's land")
            .interaction(&[STRIP_MINE])
            .battlefield(P0, &[LADY])
            .battlefield(P1, &[STRIP_MINE, Card::Island])
            .at(2, P1, TurnStep::PrecombatMain)
            .library(P0, &[Card::Forest; 5])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                THEM.activates(STRIP_MINE, 1),
                THEM.targets(Card::Island),
                Resolve,
                advance_to(2, TurnStep::End),
                stack(0),
            ]),
    ];
}
