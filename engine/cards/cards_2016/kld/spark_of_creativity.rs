// Generated from the card store by `just card header`: notes go below the end marker.
//! Spark of Creativity {R}
//! Sorcery
//!
//! Choose target creature. Exile the top card of your library. You may have Spark of Creativity
//! deal damage to that creature equal to the exiled card's mana value. If you don't, you may play
//! that card until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkOfCreativity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(top_of_library(&Players::You, 1)),
            may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::ManaValue(those()),
                },
            ),
            if_then(
                Condition::Not(&Condition::Did),
                &permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played(),
                ),
            ),
        ]))])
    .card();
