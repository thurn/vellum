// Generated from the card store by `just card header`: notes go below the end marker.
//! Glint-Sleeve Siphoner {1}{B}
//! Creature — Human Rogue, 2/1
//!
//! Menace
//! Whenever this creature enters or attacks, you get {E} (an energy counter).
//! At the beginning of your upkeep, you may pay {E}{E}. If you do, you draw a card and you lose 1
//! life.
// End of the generated card header.
// Provisional (unread d51e5eea0764, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = add_player_counters(you(), CounterKind::Energy, 1);

pub static CARD: CardDef = Printed::GlintSleeveSiphoner
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 2)],
                ),
            ),
            if_then(
                if_you_do(),
                &sequence(&[draw(you(), 1), lose_life(you(), 1)]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(2)
        .says_you_at(&[1, 2])
        .joined(&[Join::Stop, Join::And])])
    .card();
