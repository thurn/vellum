// Generated from the card store by `just card header`: notes go below the end marker.
//! Impending Flux {2}{R}
//! Sorcery
//!
//! Paradox — Impending Flux deals X damage to each opponent and each creature they control, where X
//! is 1 plus the number of spells you've cast from anywhere other than your hand this turn.
//! Foretell {1}{R}{R} (During your turn, you may pay {2} and exile this card from your hand face
//! down. Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CAST_OUTSIDE_HAND: Amount = Amount::Difference(
    &Amount::SpellsCast(Players::You),
    &Amount::Tally(Players::You, Tally::SpellsCastFromHand, Span::ThisTurn),
);

pub static CARD: CardDef = Printed::ImpendingFlux
    .abilities(&[
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Both(
                Players::EachOpponent,
                permanents_controlled_by(&Players::EachOpponent, creature()),
            ),
            amount: Amount::Plus(1, &CAST_OUTSIDE_HAND),
        }),
        Ability::foretell(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Paradox")])
    .casting(&[CastingOption::Foretell(mana("{1}{R}{R}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::ImpendingFlux;

    const FORETOLD_CAST: Action = Action::Cast {
        player: P0,
        card: SPELL,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Impending Flux cast after it was foretold counts itself")
                .hand(P0, &[SPELL])
                .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
                .library(P0, &[Card::Island; 10])
                .library(P1, &[Card::Island; 10])
                .actions(&[
                    ME.activates(SPELL, 1),
                    advance_to(3, TurnStep::PrecombatMain),
                    FORETOLD_CAST,
                    Resolve,
                    THEM.life(18),
                ]),
        ];
}
