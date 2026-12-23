// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunset Saboteur {1}{B}
//! Creature — Human Rogue, 4/1
//!
//! Menace
//! Ward—Discard a card.
//! Whenever this creature attacks, put a +1/+1 counter on target creature an opponent controls.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunsetSaboteur
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SABOTEUR: &str = Card::SunsetSaboteur;

    /// The opponent casts a removal spell at the Saboteur, and its ward trigger resolves.
    const fn warded(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SABOTEUR])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal, Card::Plains, Card::Swamp])
    }

    pub const SCENARIOS: &[Scenario] = &[
        warded("Declining to discard to ward counters the spell").actions(&[
            THEM.casts(Prop::Removal),
            stack(2),
            Resolve,
            THEM.no(),
            stack(0),
            THEM.has(Zone::Graveyard, Prop::Removal, 1),
            THEM.has(Zone::Hand, Card::Plains, 1),
            THEM.has(Zone::Hand, Card::Swamp, 1),
            ME.controls(SABOTEUR, 1),
        ]),
        warded("Discarding to ward lets the spell resolve").actions(&[
            THEM.casts(Prop::Removal),
            stack(2),
            Resolve,
            THEM.yes(),
            THEM.picks(Card::Swamp),
            THEM.has(Zone::Graveyard, Card::Swamp, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, SABOTEUR, 1),
        ]),
    ];
}
