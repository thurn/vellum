// Generated from the card store by `just card header`: notes go below the end marker.
//! Garza's Assassin {B}{B}{B}
//! Creature — Human Assassin, 2/2
//!
//! Sacrifice this creature: Destroy target nonblack creature.
//! Recover—Pay half your life, rounded up. (When another creature is put into your graveyard from
//! the battlefield, you may pay half your life, rounded up. If you do, return this card from your
//! graveyard to your hand. Otherwise, exile this card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GarzasAssassin
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::recover(Cost::part(&CostPart::LifeFor(&Amount::Half {
            of: &Amount::Life(Players::You),
            round_up: true,
        }))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASSASSIN: &str = Card::GarzasAssassin;
    const BEARS: &str = Card::GrizzlyBears;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("its own death does not trigger its recover, and a later one does")
                .interaction(&[BOLT, Card::LlanowarElves])
                .battlefield(P0, &[ASSASSIN, BEARS, Card::Mountain])
                .battlefield(P1, &[Card::LlanowarElves])
                .hand(P0, &[BOLT])
                .actions(&[
                    ME.activates(ASSASSIN, 0),
                    ME.targets(Card::LlanowarElves),
                    stack(1),
                    Resolve,
                    stack(0),
                    ME.has(Zone::Graveyard, ASSASSIN, 1),
                    ME.casts(BOLT),
                    ME.targets(BEARS),
                    Resolve,
                    stack(1),
                    Resolve,
                    ME.yes(),
                    ME.life(10),
                    ME.has(Zone::Hand, ASSASSIN, 1),
                ]),
        ];
}
