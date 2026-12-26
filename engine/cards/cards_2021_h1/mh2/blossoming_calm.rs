// Generated from the card store by `just card header`: notes go below the end marker.
//! Blossoming Calm {W}
//! Instant
//!
//! You gain hexproof until your next turn. You gain 2 life.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlossomingCalm
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Player(PlayerRules::HEXPROOF),
                    when: When::AsUsual,
                },
                Duration::UntilYourNextTurn,
            ),
            gain_life(you(), 2),
        ])),
        Ability::rebound(),
    ])
    .card();
