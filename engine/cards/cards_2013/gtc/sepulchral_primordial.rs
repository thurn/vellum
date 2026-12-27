// Generated from the card store by `just card header`: notes go below the end marker.
//! Sepulchral Primordial {5}{B}{B}
//! Creature — Avatar, 5/4
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! When this creature enters, for each opponent, you may put up to one target creature card from
//! that player's graveyard onto the battlefield under your control.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SepulchralPrimordial
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(TargetKind::GraveyardCard, creature()).for_each_opponent())
        // "You may put": any of the targets can be left, and the rest enter together.
        .effect(&sequence(&[
            choose_any_number(you(), target(), Prompt::new(Purpose::Choose)),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRIMORDIAL: &str = Card::SepulchralPrimordial;
    const BEARS: &str = Prop::Vanilla;
    const FLIER: &str = Prop::Flier;
    const SWAMP: &str = Card::Swamp;
    const SEVEN_SWAMPS: &[&str] = &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP];

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sepulchral Primordial takes a creature from each opponent's graveyard")
                .seats(3)
                .hand(P0, &[PRIMORDIAL])
                .battlefield(P0, SEVEN_SWAMPS)
                .graveyard(P1, &[BEARS])
                .graveyard(P2, &[FLIER])
                .actions(&[
                    ME.casts(PRIMORDIAL),
                    Resolve,
                    ME.target_count(2),
                    ME.targets(BEARS),
                    Resolve,
                    ME.picks_up_to(BEARS),
                    ME.picks_up_to(FLIER),
                    ME.controls(BEARS, 1),
                    ME.controls(FLIER, 1),
                ]),
        ];
}
