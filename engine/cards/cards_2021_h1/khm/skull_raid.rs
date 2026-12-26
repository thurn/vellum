// Generated from the card store by `just card header`: notes go below the end marker.
//! Skull Raid {3}{B}
//! Sorcery
//!
//! Target opponent discards two cards. If fewer than two cards were discarded this way, you draw
//! cards equal to the difference.
//! Foretell {1}{B} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullRaid
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                discard(target_player(), 2),
                if_then(
                    Condition::Compare(Amount::ThatMany, Comparison::LessThan, Amount::Fixed(2)),
                    &Effect::Draw {
                        player: you(),
                        count: Amount::Difference(&Amount::Fixed(2), &Amount::ThatMany),
                    },
                ),
            ])),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{1}{B}"))])
    .card();
