// Generated from the card store by `just card header`: notes go below the end marker.
//! Bumi, Unleashed {3}{R}{G}
//! Legendary Creature — Human Noble Ally, 5/4
//!
//! Trample
//! When Bumi enters, earthbend 4.
//! Whenever Bumi deals combat damage to a player, untap all lands you control. After this phase,
//! there is an additional combat phase. Only land creatures can attack during that combat phase.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Only land creatures can attack during that combat phase."
static ONLY_LAND_CREATURES: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Attack {
        attackers: permanents(Filter::All(&[creature(), nonland()])),
        unless_defender_controls: None,
    },
    when: When::Never,
};

pub static CARD: CardDef = Printed::BumiUnleashed
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&earthbend(target(), Amount::Fixed(4))).target(&earthbend_target()),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Untap(permanents(Filter::All(&[land(), yours()]))),
            Effect::AdditionalPhases {
                after: TurnPhase::Combat,
                phases: &[TurnPhase::Combat],
                only: Some(&ONLY_LAND_CREATURES),
            },
        ])),
    ])
    .card();
