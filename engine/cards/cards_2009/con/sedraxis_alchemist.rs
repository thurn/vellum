// Generated from the card store by `just card header`: notes go below the end marker.
//! Sedraxis Alchemist {2}{B}
//! Creature — Zombie Wizard, 2/2
//!
//! When this creature enters, if you control a blue permanent, return target nonland permanent to
//! its owner's hand.
// End of the generated card header.
// Provisional (unread 810cf31c9715, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SedraxisAlchemist
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::BLUE),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ALCHEMIST: &str = Card::SedraxisAlchemist;
    const SWAMP: &str = Card::Swamp;
    const BEAR: &str = Prop::GreenCreature;
    const WHITE: &str = Prop::GreenWhiteCreature;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Without a blue permanent nothing returns")
        .battlefield(P0, &[WHITE, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[ALCHEMIST])
        .battlefield(P1, &[BEAR])
        .actions(&[
            ME.casts(ALCHEMIST),
            Resolve,
            ME.controls(ALCHEMIST, 1),
            THEM.controls(BEAR, 1),
        ])];
}
