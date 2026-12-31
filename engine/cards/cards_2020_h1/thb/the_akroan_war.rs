// Generated from the card store by `just card header`: notes go below the end marker.
//! The Akroan War {3}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Gain control of target creature for as long as this Saga remains on the battlefield.
//! II — Until your next turn, creatures your opponents control attack each combat if able.
//! III — Each tapped creature deals damage to itself equal to its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TAPPED_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Tapped,
]));

pub static CARD: CardDef = Printed::TheAkroanWar
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::REMAINS),
            )),
        Ability::chapter(2).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::MustAttack(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                when: When::AsUsual,
            },
            Duration::UntilYourNextTurn,
        )),
        Ability::chapter(3).effect(&damage_to_themselves(TAPPED_CREATURES)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAR: &str = Card::TheAkroanWar;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The stolen creature returns once the Saga is sacrificed")
                .battlefield(P0, &[Card::Mountain; 4])
                .hand(P0, &[WAR])
                .library(P0, &[Card::Mountain; 3])
                .battlefield(P1, &[Prop::Vanilla])
                .library(P1, &[Card::Forest; 3])
                .actions(&[
                    ME.casts(WAR),
                    Resolve,
                    Resolve,
                    ME.controls(Prop::Vanilla, 1),
                    advance_to(3, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(5, TurnStep::PrecombatMain),
                    Resolve,
                    ME.has(Zone::Graveyard, WAR, 1),
                    THEM.controls(Prop::Vanilla, 1),
                ]),
        ];
}
