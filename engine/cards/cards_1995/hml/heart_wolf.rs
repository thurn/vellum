// Generated from the card store by `just card header`: notes go below the end marker.
//! Heart Wolf {3}{R}
//! Creature — Wolf, 2/2
//!
//! First strike
//! {T}: Target Dwarf creature gets +2/+0 and gains first strike until end of turn. When that
//! creature leaves the battlefield this turn, sacrifice this creature. Activate only during combat.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartWolf
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::TAP)
            .only_if(&const { during(None, TurnPoint::Phase(TurnPhase::Combat)) })
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Dwarf),
            ])))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 0),
                        Modification::AddKeywords(Keywords::FIRST_STRIKE),
                    ],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Leaves,
                    vellum_card::Subject::Carried(Filter::Any),
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WOLF: &str = Card::HeartWolf;
    const DWARF: &str = Card::DwarvenSeaClan;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Heart Wolf is sacrificed when the Dwarf it pumped leaves the battlefield",
    )
    .interaction(&[DWARF, BOLT])
    .battlefield(P0, &[WOLF, DWARF, Card::Mountain])
    .hand(P0, &[BOLT])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.activates(WOLF, 0),
        ME.targets(DWARF),
        Resolve,
        ME.casts(BOLT),
        ME.targets(DWARF),
        Resolve,
        ME.controls(WOLF, 1),
        stack(1),
        Resolve,
        ME.controls(WOLF, 0),
        ME.has(Zone::Graveyard, WOLF, 1),
    ])];
}
