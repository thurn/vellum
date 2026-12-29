// Generated from the card store by `just card header`: notes go below the end marker.
//! Benthic Anomaly {6}{U}
//! Creature — Eldrazi Serpent, 7/8
//!
//! Devoid (This card has no color.)
//! When you cast this spell, for each opponent, choose a creature that player controls. Create a
//! token that's a copy of one of those creatures, except its power is equal to the total power of
//! those creatures, its toughness is equal to the total toughness of those creatures, and it's a
//! colorless Eldrazi creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ColorWords;

const CHOOSE: Prompt = Prompt::new(Purpose::Choose).most(1);

pub static CARD: CardDef = Printed::BenthicAnomaly
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ChooseOneForEachPlayer {
                players: each_opponent(),
                among: creature(),
                prompt: CHOOSE,
            }),
            Effect::Choose {
                player: you(),
                among: those(),
                prompt: CHOOSE,
                optional: false,
                hidden: false,
            },
            create_copy_except(you(), those(), ExceptIx::new(0)),
        ]))])
    .excepts(&[CopyException(&[
        CopyChange::GroupPowerToughness,
        CopyChange::Colors(ColorWords::new(Colors::NONE)),
        CopyChange::SetCardTypes(Types::CREATURE),
        CopyChange::CreatureType(Subtype::Eldrazi),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
