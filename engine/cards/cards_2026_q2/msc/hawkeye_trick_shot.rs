// Generated from the card store by `just card header`: notes go below the end marker.
//! Hawkeye, Trick Shot {3}{R}
//! Legendary Creature — Human Archer Hero, 3/4
//!
//! Reach, first strike
//! Whenever Hawkeye or another Hero you control enters, it deals damage equal to the number of
//! Heroes you control to any target.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{SpecIx, Subject, TriggerEvent};

const HERO_OF_YOURS: Filter =
    Filter::All(&[Filter::Subtype(Subtype::Hero), Filter::Whose(&Players::You)]);

const HAWKEYE_OR_HERO: Trigger = Trigger::of(TriggerEvent::Enters, Subject::ThisOr(HERO_OF_YOURS));

pub static CARD: CardDef = Printed::HawkeyeTrickShot
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::REACH))
    .abilities(&[Ability::triggered(&HAWKEYE_OR_HERO)
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Count(&permanents(HERO_OF_YOURS)),
        })])
    .card();
