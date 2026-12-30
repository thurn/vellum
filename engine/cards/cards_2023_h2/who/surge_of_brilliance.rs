// Generated from the card store by `just card header`: notes go below the end marker.
//! Surge of Brilliance {1}{U}
//! Instant
//!
//! Paradox — Draw a card for each spell you've cast this turn from anywhere other than your hand.
//! Foretell {1}{U} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CAST_OUTSIDE_HAND: Amount = Amount::Difference(
    &Amount::SpellsCast(Players::You),
    &Amount::Tally(Players::You, Tally::SpellsCastFromHand, Span::ThisTurn),
);

pub static CARD: CardDef = Printed::SurgeOfBrilliance
    .abilities(&[
        Ability::spell().effect(&Effect::Draw {
            player: you(),
            count: CAST_OUTSIDE_HAND,
        }),
        Ability::foretell(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Paradox")])
    .casting(&[CastingOption::Foretell(mana("{1}{U}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::SurgeOfBrilliance;

    const FORETOLD_CAST: Action = Action::Cast {
        player: P0,
        card: SPELL,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Surge of Brilliance cast after it was foretold counts itself")
                .hand(P0, &[SPELL])
                .battlefield(P0, &[Card::Island, Card::Island])
                .library(P0, &[Card::Island; 10])
                .library(P1, &[Card::Island; 10])
                .actions(&[
                    ME.activates(SPELL, 1),
                    advance_to(3, TurnStep::PrecombatMain),
                    FORETOLD_CAST,
                    Resolve,
                    ME.has_cards(Zone::Hand, 2),
                ]),
        ];
}
