// Generated from the card store by `just card header`: notes go below the end marker.
//! Reincarnation {1}{G}{G}
//! Instant
//!
//! Choose target creature. When that creature dies this turn, return a creature card from its
//! owner's graveyard to the battlefield under the control of that creature's owner.
// End of the generated card header.

use crate::prelude::*;

const OWNER: Players = Players::OwnerOf(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::Reincarnation
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&delay_with(1, target())),
        Ability::triggered(&Trigger::carried_dies_this_turn()).effect(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Graveyard, &OWNER, creature()),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), OWNER)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
