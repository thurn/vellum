// Generated from the card store by `just card header`: notes go below the end marker.
//! Social Snub {1}{W}{B}
//! Sorcery
//!
//! When you cast this spell while you control a creature, you may copy this spell.
//! Each player sacrifices a creature of their choice. Each opponent loses 1 life and you gain 1
//! life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROL_A_CREATURE: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[creature(), yours()]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::SocialSnub
    .abilities(&[
        Trigger::CAST
            .while_(&CONTROL_A_CREATURE)
            .on_the_stack()
            .effect(&may(you(), &copy_spell_keeping_targets(Objects::This))),
        Ability::spell().effect(&sequence(&[
            sacrifice_chosen(each_player(), Filter::Types(Types::CREATURE), 1),
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop, Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SNUB: &str = Card::SocialSnub;
    const PLAINS: &str = Card::Plains;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Social Snub drains each of two opponents and gains one life")
                .seats(3)
                .battlefield(P0, &[PLAINS, SWAMP, SWAMP])
                .hand(P0, &[SNUB])
                .actions(&[ME.casts(SNUB), Resolve, ME.life(21), THEM.life(19)]),
        ];
}
