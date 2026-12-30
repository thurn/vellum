// Generated from the card store by `just card header`: notes go below the end marker.
//! Shard of the Nightbringer {5}{B}{B}{B}
//! Creature — C'tan, 8/8
//!
//! Flying
//! Drain Life — When this creature enters, if you cast it, target opponent loses half their life,
//! rounded up. You gain life equal to the life lost this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShardOfTheNightbringer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Cast(Objects::This))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::Half {
                    of: &Amount::Life(target_player()),
                    round_up: true,
                },
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Drain Life")])
    .card();
