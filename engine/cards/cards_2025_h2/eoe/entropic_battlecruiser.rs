// Generated from the card store by `just card header`: notes go below the end marker.
//! Entropic Battlecruiser {3}{B}
//! Artifact — Spacecraft, 3/10
//!
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
//! 1+ | Whenever an opponent discards a card, they lose 3 life.
//! 8+ | Flying, deathtouch
//! Whenever this Spacecraft attacks, each opponent discards a card. Each opponent who can't loses 3
//! life.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each opponent discards a card. Each opponent who can't loses 3 life."
static DISCARD_OR_LOSE: Effect = for_each_player(
    each_opponent(),
    &sequence(&[
        discard(that_player(), 1),
        if_then(
            Condition::Not(&Condition::Did),
            &lose_life(that_player(), 3),
        ),
    ]),
);

pub static CARD: CardDef = Printed::EntropicBattlecruiser
    .abilities(&[
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<1>(&[Modification::grant(0)])),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(10)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::DEATHTOUCH)),
            Modification::grant(1),
        ])),
    ])
    .grants(&[
        Ability::triggered(&Trigger::discards(each_opponent()))
            .effect(&lose_life(that_player(), 3)),
        whenever_attacks(&DISCARD_OR_LOSE),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
