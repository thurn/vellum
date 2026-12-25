// Generated from the card store by `just card header`: notes go below the end marker.
//! Gríma Wormtongue {2}{B}
//! Legendary Creature — Human Advisor, 1/4
//!
//! Your opponents can't gain life.
//! {T}, Sacrifice another creature: Target player loses 1 life. If the sacrificed creature was
//! legendary, amass Orcs 2.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ORC_ARMY, ORCS};

pub static CARD: CardDef = Printed::GrimaWormtongue
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_another(creature()),
        ]))
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            if_then(
                Condition::Is(
                    Objects::Paid(CostAction::Sacrifice),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ),
                &amass(ORCS, 2),
            ),
        ])),
    ])
    .card()
    .creating(&[&ORC_ARMY]);
