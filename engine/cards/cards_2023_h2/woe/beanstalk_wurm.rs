// Generated from the card store by `just card header`: notes go below the end marker.
//! Beanstalk Wurm {4}{G}
//! Creature — Plant Wurm, 5/4
//!
//! Reach
//!
//! Plant Beans {1}{G}
//! Sorcery — Adventure
//!
//! You may play an additional land this turn. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Provisional (unread f08a0cea39e3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BeanstalkWurm,
    PrintedShape::BeanstalkWurm,
    &[
        Printed::BeanstalkWurm.keywords(Keywords::REACH),
        Printed::PlantBeans.abilities(&[Ability::spell().effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::ExtraLandPlays(1),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))]),
    ],
);
