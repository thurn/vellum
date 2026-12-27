// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogis's Marauder {2}{B}
//! Creature — Human Berserker, 2/2
//!
//! When this creature enters, up to X target creatures each gain intimidate and haste until end of
//! turn, where X is your devotion to black. (A creature with intimidate can't be blocked except by
//! artifact creatures and/or creatures that share a color with it. Each {B} in the mana costs of
//! permanents you control counts toward your devotion to black.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DEVOTION: Amount = Amount::Devotion {
    players: Players::You,
    colors: Colors::BLACK,
};

pub static CARD: CardDef = Printed::MogissMarauder
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_amount(
            &DEVOTION,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::AddKeywords(Keywords::INTIMIDATE),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MARAUDER: &str = Card::MogissMarauder;

    /// The Marauder's own {B} counts towards the devotion, so with another black permanent the
    /// trigger offers zero, one or two targets.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Mogis's Marauder offers up to its devotion of targets")
            .hand(P0, &[MARAUDER])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::HiredBlade,
                    Prop::Vanilla,
                ],
            )
            .actions(&[
                ME.casts(MARAUDER),
                Resolve,
                ME.deciding(DecisionKind::TargetCount, 3),
                ME.target_count(2),
                ME.targets(MARAUDER),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(MARAUDER, 1),
            ]),
        Scenario::new("Mogis's Marauder with devotion one offers one target, or none")
            .hand(P0, &[MARAUDER])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Prop::Vanilla])
            .actions(&[
                ME.casts(MARAUDER),
                Resolve,
                ME.deciding(DecisionKind::TargetCount, 2),
                ME.target_count(0),
                Resolve,
                ME.controls(MARAUDER, 1),
            ]),
    ];
}
