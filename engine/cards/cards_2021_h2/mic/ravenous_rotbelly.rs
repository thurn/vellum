// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Rotbelly {4}{B}
//! Creature — Zombie Horror, 4/5
//!
//! When this creature enters, you may sacrifice up to three Zombies. When you sacrifice one or more
//! Zombies this way, each opponent sacrifices that many creatures of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::RavenousRotbelly
    .abilities(&[
        when_enters(&sequence(&[
            Effect::ChooseCards {
                player: you(),
                among: permanents(Filter::All(&[yours(), Filter::Subtype(Subtype::Zombie)])),
                count: Amount::Fixed(3),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Sacrifice),
            },
            sacrifice(those()),
            reflexive_carrying(if_you_do(), 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::SacrificeChosen {
            player: each_opponent(),
            filter: creature(),
            count: Amount::Carried,
            distinct_types: Types::NONE,
            other: false,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
