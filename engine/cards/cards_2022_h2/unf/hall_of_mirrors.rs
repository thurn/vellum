// Generated from the card store by `just card header`: notes go below the end marker.
//! Hall of Mirrors
//! Artifact — Attraction
//!
//! Visit — Choose target creature you control. Each other creature you control becomes a copy of
//! that creature until end of turn, except it isn't legendary.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHERS: Objects = permanents(Filter::All(&[
    creature_you_control(),
    Filter::Not(&Filter::OneOf(&target())),
]));

pub static CARD: CardDef = Printed::HallOfMirrors
    .abilities(&[visit(&Effect::BecomeCopy {
        objects: OTHERS,
        of: target(),
        except: Some(ExceptIx::new(0)),
        duration: Duration::EndOfTurn,
    })
    .target(&TargetSpec::permanent(creature_you_control()))])
    .excepts(&[CopyException::NOT_LEGENDARY])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HALL: &str = Card::HallOfMirrors;
    const ISAMARU: &str = Card::IsamaruHoundOfKonda;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hall of Mirrors makes nonlegendary copies until end of turn")
                .interaction(&[ISAMARU])
                .battlefield(P0, &[HALL, ISAMARU, Prop::Vanilla, Prop::Flier])
                .battlefield(P1, &[Prop::Vanilla])
                .visits(P0, 6)
                .actions(&[
                    ME.targets(ISAMARU),
                    Resolve,
                    ME.controls(ISAMARU, 3),
                    THEM.controls(Prop::Vanilla, 1),
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(2, TurnStep::Upkeep),
                    ME.controls(ISAMARU, 1),
                    ME.controls(Prop::Vanilla, 1),
                    ME.controls(Prop::Flier, 1),
                ]),
        ];
}
