// Generated from the card store by `just card header`: notes go below the end marker.
//! Summoning Trap {4}{G}{G}
//! Instant — Trap
//!
//! If a creature spell you cast this turn was countered by a spell or ability an opponent
//! controlled, you may pay {0} rather than pay this spell's mana cost.
//! Look at the top seven cards of your library. You may put a creature card from among them onto
//! the battlefield. Put the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummoningTrap
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        7,
        &Choose {
            count: 1,
            up_to: true,
            filter: Filter::Types(Types::CREATURE),
            to: PutTo::Battlefield { tapped: false },
            different: None,
        },
        LibraryRest::Bottom(LibraryOrder::Any),
    ))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Tally(
                Players::You,
                Tally::CreatureSpellCounteredByOpponent,
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        ManaCost::NONE,
        &[],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRAP: &str = Card::SummoningTrap;
    /// Casts the Trap for its alternative cost.
    const SPRING: Action = Action::Cast {
        player: P0,
        card: TRAP,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An opponent who countered your creature spell makes the Trap free")
                .battlefield(P0, &[Card::Forest; 2])
                .battlefield(P1, &[Card::Island; 2])
                .hand(P0, &[Prop::GreenCreature, TRAP])
                .hand(P1, &[Prop::Instant])
                .library(P0, &[Prop::GreenWhiteCreature, Card::Island])
                .actions(&[
                    ME.casts(Prop::GreenCreature),
                    THEM.casts(Prop::Instant),
                    ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                    SPRING,
                    Resolve,
                    ME.yes(),
                    ME.controls(Prop::GreenWhiteCreature, 1),
                ]),
        ];
}
