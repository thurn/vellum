// Generated from the card store by `just card header`: notes go below the end marker.
//! Archive Trap {3}{U}{U}
//! Instant — Trap
//!
//! If an opponent searched their library this turn, you may pay {0} rather than pay this spell's
//! mana cost.
//! Target opponent mills thirteen cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchiveTrap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&mill(target_player(), 13))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Tally(
                Players::EachOpponent,
                Tally::SearchedLibrary,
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

    const TRAP: &str = Card::ArchiveTrap;
    /// Casts the Trap for its alternative cost.
    const SPRING: Action = Action::Cast {
        player: P0,
        card: TRAP,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    /// Player 1 may search their library as Player 0's Assassin's Trophy destroys their land. The
    /// library holds only the Forests that Archive Trap mills.
    const fn trophy(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[Card::AssassinsTrophy])
            .battlefield(P0, &[Card::Swamp, Card::Forest])
            .battlefield(P1, &[Card::Island])
            .hand(P0, &[Card::AssassinsTrophy, TRAP])
            .library(P1, &[Card::Forest; 15])
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            trophy("An opponent who searched their library makes the Trap free").actions(&[
                ME.casts(Card::AssassinsTrophy),
                Resolve,
                THEM.yes(),
                THEM.picks_up_to(Card::Forest),
                THEM.controls(Card::Forest, 1),
                SPRING,
                Resolve,
                THEM.has_cards(Zone::Library, 1),
                // The Island, and the thirteen cards milled.
                THEM.has_cards(Zone::Graveyard, 14),
            ]),
        ];
}
