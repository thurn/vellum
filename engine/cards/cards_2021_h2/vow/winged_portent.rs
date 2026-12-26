// Generated from the card store by `just card header`: notes go below the end marker.
//! Winged Portent {1}{U}{U}
//! Instant
//!
//! Cleave {4}{G}{U} (You may cast this spell for its cleave cost. If you do, remove the words in
//! square brackets.)
//! Draw a card for each creature you control [with flying].
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingedPortent
    .abilities(&[
        Ability::spell().effect(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
                Filter::Whose(&Players::You),
            ]))),
        }),
        Ability::spell().effect(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        }),
    ])
    .casting(&[CastingOption::cleave(mana("{4}{G}{U}"), 1)])
    .card();
