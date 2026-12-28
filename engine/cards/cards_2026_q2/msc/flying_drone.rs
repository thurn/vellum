// Generated from the card store by `just card header`: notes go below the end marker.
//! Flying Drone {1}{U}
//! Artifact Creature — Robot Scout, 1/2
//!
//! Flying, vigilance
//! {1}{U}, {T}: Draw a card, then discard a card. This ability costs {1}{U} less to activate if
//! another creature with flying entered the battlefield under your control this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FLIER: Filter = Filter::All(&[creature(), Filter::Keywords(Keywords::FLYING)]);

const ANOTHER_FLIER_ENTERED: Condition = Condition::EnteredThisTurnUnder {
    players: Players::You,
    filter: &FLIER,
    another: true,
};

pub static CARD: CardDef = Printed::FlyingDrone
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))
            .costs_less_mana_if(&ActivationReduction {
                mana: mana("{1}{U}"),
                condition: ANOTHER_FLIER_ENTERED,
            }),
    ])
    .card();
