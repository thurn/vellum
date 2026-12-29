// Generated from the card store by `just card header`: notes go below the end marker.
//! Blighted Blackthorn {4}{B}
//! Creature — Treefolk Warlock, 3/7
//!
//! Whenever this creature enters or attacks, you may blight 2. If you do, you draw a card and lose
//! 1 life. (To blight 2, put two -1/-1 counters on a creature you control.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = may(
    you(),
    &sequence(&[
        Effect::Keyword(&KeywordEffect::Blight {
            player: Players::You,
            count: Amount::Fixed(2),
        }),
        if_then(
            Condition::Did,
            &sequence(&[draw(you(), 1), lose_life(you(), 1)]),
        ),
    ]),
);

pub static CARD: CardDef = Printed::BlightedBlackthorn
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .wordings(&[
        Wording::of(0)
            .says_you_at(&[0])
            .joined(&[Join::Stop, Join::And]),
        Wording::of(1)
            .says_you_at(&[0])
            .joined(&[Join::Stop, Join::And]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
