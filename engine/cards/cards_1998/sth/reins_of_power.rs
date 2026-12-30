// Generated from the card store by `just card header`: notes go below the end marker.
//! Reins of Power {2}{U}{U}
//! Instant
//!
//! Untap all creatures you control and all creatures target opponent controls. You and that
//! opponent each gain control of all creatures the other controls until end of turn. Those
//! creatures gain haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static TARGETED: Players = Players::Target(SpecIx::new(0));
const fn mine() -> Objects {
    permanents(creature_you_control())
}

const fn theirs() -> Objects {
    permanents_controlled_by(&TARGETED, Filter::Types(Types::CREATURE))
}

/// The creatures of both players, to untap and to give haste.
const fn both() -> Objects {
    Objects::And(&const { mine() }, &const { theirs() })
}

pub static CARD: CardDef = Printed::ReinsOfPower
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::Untap(both()),
            // The first takes the opponent's creatures, which the second then leaves out, so
            // that neither takes back what the other moved.
            modify(
                theirs(),
                &[Modification::ControlBy(&Players::You)],
                Duration::EndOfTurn,
            ),
            modify(
                Objects::ExceptThose(&const { mine() }),
                &[Modification::ControlBy(&TARGETED)],
                Duration::EndOfTurn,
            ),
            modify(
                both(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An opponent with no creatures still gets all of yours")
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Prop::Vanilla,
                    ],
                )
                .hand(P0, &[Card::ReinsOfPower])
                .at(1, P0, TurnStep::PrecombatMain)
                .actions(&[
                    ME.casts(Card::ReinsOfPower),
                    Resolve,
                    THEM.controls(Prop::Vanilla, 1),
                    ME.controls(Prop::Vanilla, 0),
                ]),
        ];
}
