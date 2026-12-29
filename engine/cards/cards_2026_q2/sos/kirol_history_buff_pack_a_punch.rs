// Generated from the card store by `just card header`: notes go below the end marker.
//! Kirol, History Buff {R}{W}
//! Legendary Creature — Vampire Cleric, 2/3
//!
//! Whenever one or more cards leave your graveyard, Kirol becomes prepared. (While it's prepared,
//! you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Pack a Punch {1}{R}{W}
//! Sorcery
//!
//! Mill a card. Put two +1/+1 counters on target creature. It gains trample until end of turn.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::KirolHistoryBuffPackAPunch,
    PrintedShape::KirolHistoryBuff,
    &[
        Printed::KirolHistoryBuff.abilities(&[Ability::triggered(
            &Trigger::leaves_graveyard(Players::You, Filter::Any).batched(),
        )
        .effect(&PREPARE)]),
        Printed::PackAPunch.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &sequence(&[
                mill(you(), 1),
                add_counters(target(), CounterKind::PlusOne, 2),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ]),
        )]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Kirol is prepared when a card leaves your graveyard")
                .interaction(&[Card::GrizzlyBears, Card::RaiseDead])
                .battlefield(P0, &[Card::KirolHistoryBuffPackAPunch, Card::Swamp])
                .graveyard(P0, &[Card::GrizzlyBears])
                .hand(P0, &[Card::RaiseDead])
                .actions(&[
                    ME.casts(Card::RaiseDead),
                    Resolve,
                    Resolve,
                    ME.has(Zone::Exile, "Pack a Punch", 1),
                ]),
        ];
}
