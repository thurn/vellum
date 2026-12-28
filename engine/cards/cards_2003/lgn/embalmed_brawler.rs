// Generated from the card store by `just card header`: notes go below the end marker.
//! Embalmed Brawler {2}{B}
//! Creature — Zombie, 2/2
//!
//! Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Zombie card you reveal in
//! your hand.)
//! Whenever this creature attacks or blocks, you lose 1 life for each +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = Effect::LoseLife {
    player: you(),
    amount: Amount::Counters(Objects::This, CounterKind::PlusOne),
};

pub static CARD: CardDef = Printed::EmbalmedBrawler
    .abilities(&[
        Ability::amplify(1),
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .wordings(&[
        Wording::of(1).says_you().refers(&[(1, Reference::It)]),
        Wording::of(2).says_you(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
