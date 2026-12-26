// Generated from the card store by `just card header`: notes go below the end marker.
//! You Find Some Prisoners {1}{R}
//! Instant
//!
//! Choose one —
//! • Break Their Chains — Destroy target artifact.
//! • Interrogate Them — Exile the top three cards of target opponent's library. Choose one of them.
//! Until the end of your next turn, you may play that card, and you may spend mana as though it
//! were mana of any color to cast it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::YouFindSomePrisoners
    .abilities(&[Ability::modal(&Modal::choose_one(&[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
            )
            .costed(ManaCost::NONE, Some("Break Their Chains")),
            Mode::new(
                &sequence(&[
                    exile(top_of_library(&target_player(), 3)),
                    choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfYourNextTurn,
                        CastTerms::PLAIN.played().any_color(),
                    ),
                ]),
                &[TargetSpec::opponent()],
            )
            .costed(ManaCost::NONE, Some("Interrogate Them")),
    ]))])
    .card();
