// Generated from the card store by `just card header`: notes go below the end marker.
//! Ms. Marvel, Elastic Ally {2}{G/W}
//! Legendary Creature — Mutant Inhuman Hero, 2/2
//!
//! Reach
//! When Ms. Marvel enters, target creature gets +2/+0 until end of turn.
//! Whenever a creature you control with power greater than its base power deals combat damage to a
//! player, draw a card. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const BOOSTED: Filter = Filter::All(&[creature(), yours(), power_above_base()]);

pub static CARD: CardDef = Printed::MsMarvelElasticAlly
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
        // With one trigger a turn, "one or more" creatures trigger as "a creature" does.
        Ability::triggered(&Trigger::combat_damage_batch(BOOSTED, Players::EachPlayer))
            .effect(&draw(you(), 1))
            .triggers_once_each_turn(),
    ])
    .card();
