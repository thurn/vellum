// Generated from the card store by `just card header`: notes go below the end marker.
//! Evil Twin {2}{U}{B}
//! Creature — Shapeshifter, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield, except it has
//! "{U}{B}, {T}: Destroy target creature with the same name as this creature."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvilTwin
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::CREATURE),
        Some(ExceptIx::new(0)),
    ))])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[
        Ability::activated(Cost::of(mana("{U}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::SameNameAs(&Objects::This),
            ])))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TWIN: &str = Card::EvilTwin;
    /// The Twin that copied it can target itself, but not the opponent's: "your opponents control".
    const SCOUT: &str = Card::GladecoverScout;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the Twin destroys only a creature with the name it copied")
                .interaction(&[SCOUT])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .battlefield(P1, &[SCOUT, Prop::Flier])
                .hand(P0, &[TWIN])
                .library(P0, &[Card::Island; 3])
                .library(P1, &[Card::Island; 3])
                .actions(&[
                    ME.casts(TWIN),
                    Resolve,
                    ME.picks_up_to(SCOUT),
                    ME.controls(SCOUT, 1),
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.passes(),
                    THEM.done_attacking(),
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.activates_granted(SCOUT, 0),
                    Resolve,
                    THEM.controls(Prop::Flier, 1),
                    THEM.controls(SCOUT, 1),
                    ME.has(Zone::Graveyard, TWIN, 1),
                ]),
        ];
}
