// Generated from the card store by `just card header`: notes go below the end marker.
//! Liberty Prime, Recharged {2}{U}{R}{W}
//! Legendary Artifact Creature — Robot, 8/8
//!
//! Vigilance, trample, haste
//! Whenever Liberty Prime attacks or blocks, sacrifice it unless you pay {E}{E} (two energy
//! counters).
//! {2}, {T}, Sacrifice an artifact: You get {E}{E} and draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE_UNLESS_PAID: Effect = unless(
    &sacrifice(this()),
    you(),
    Cost::of_parts(&[CostPart::PayCounters(CounterKind::Energy, 2)]),
);

pub static CARD: CardDef = Printed::LibertyPrimeRecharged
    .keywords(
        Keywords::HASTE
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        whenever_attacks(&SACRIFICE_UNLESS_PAID),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&SACRIFICE_UNLESS_PAID)
            .in_paragraph_before(),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
            ],
        ))
        .effect(&sequence(&[
            add_player_counters(you(), CounterKind::Energy, 2),
            draw(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(2).says_you_at(&[0]).joined(&[Join::And])])
    .card();
