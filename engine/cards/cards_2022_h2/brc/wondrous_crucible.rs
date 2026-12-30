// Generated from the card store by `just card header`: notes go below the end marker.
//! Wondrous Crucible {7}
//! Artifact
//!
//! Permanents you control have ward {2}.
//! At the beginning of your end step, mill two cards, then exile a nonland card at random from your
//! graveyard. Copy it. You may cast the copy without paying its mana cost. (A copy of a permanent
//! spell becomes a token.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WondrousCrucible
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(yours()),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            Effect::Mill {
                player: you(),
                count: Amount::Fixed(2),
            },
            choose_at_random(cards_in(Zone::Graveyard, &you(), nonland())),
            exile(those()),
            may_cast_copy_free(you(), those()),
        ])),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
