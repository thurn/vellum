// Generated from the card store by `just card header`: notes go below the end marker.
//! Cobra Trap {4}{G}{G}
//! Instant — Trap
//!
//! If a noncreature permanent under your control was destroyed this turn by a spell or ability an
//! opponent controlled, you may pay {G} rather than pay this spell's mana cost.
//! Create four 1/1 green Snake creature tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Cobra Trap
static SNAKE: CardDef = Token::SnakeToken.card();

pub static CARD: CardDef = Printed::CobraTrap
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SNAKE, 4))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Tally(
                Players::You,
                Tally::NoncreatureDestroyedByOpponent,
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        mana("{G}"),
        &[],
    )])
    .card()
    .creating(&[&SNAKE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRAP: &str = Card::CobraTrap;
    /// Casts the Trap for its alternative cost.
    const SPRING: Action = Action::Cast {
        player: P0,
        card: TRAP,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An opponent who destroyed your land makes the Trap cost one green mana")
                .interaction(&[Card::AssassinsTrophy])
                .at(2, P1, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Forest, Card::Island])
                .battlefield(P1, &[Card::Swamp, Card::Forest])
                .hand(P0, &[TRAP])
                .hand(P1, &[Card::AssassinsTrophy])
                .library(P0, &[Card::Swamp; 2])
                .actions(&[
                    THEM.casts(Card::AssassinsTrophy),
                    THEM.targets(Card::Island),
                    Resolve,
                    ME.no(),
                    SPRING,
                    ME.controls("Snake Token", 4),
                ]),
        ];
}
