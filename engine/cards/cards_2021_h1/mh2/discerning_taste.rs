// Generated from the card store by `just card header`: notes go below the end marker.
//! Discerning Taste {2}{B}
//! Sorcery
//!
//! Look at the top four cards of your library. Put one of them into your hand and the rest into
//! your graveyard. You gain life equal to the greatest power among creature cards put into your
//! graveyard this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES_PUT_INTO_GRAVEYARD: Objects = Objects::Matching(
    &Objects::PutIntoGraveyardThisWay,
    Filter::Types(Types::CREATURE),
);

pub static CARD: CardDef = Printed::DiscerningTaste
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig_choose(
            you(),
            4,
            &Choose {
                count: 1,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
                different: None,
            },
            LibraryRest::Graveyard,
        ),
        Effect::GainLife {
            player: Players::You,
            amount: Amount::Greatest(Stat::Power, &CREATURES_PUT_INTO_GRAVEYARD),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
