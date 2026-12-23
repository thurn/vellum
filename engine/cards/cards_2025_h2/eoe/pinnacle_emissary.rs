// Generated from the card store by `just card header`: notes go below the end marker.
//! Pinnacle Emissary {1}{U}{R}
//! Artifact Creature — Robot, 3/3
//!
//! Whenever you cast an artifact spell, create a 1/1 colorless Drone artifact creature token with
//! flying and "This token can block only creatures with flying."
//! Warp {U/R} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Pinnacle Emissary
static DRONE: CardDef = Token::DroneToken
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Keywords(Keywords::FLYING),
        },
        when: When::AsUsual,
    })])
    .card();

pub static CARD: CardDef = Printed::PinnacleEmissary
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&create_tokens(you(), &DRONE, 1))])
    .casting(&[CastingOption::Warp(mana("{U/R}"))])
    .card()
    .creating(&[&DRONE]);
