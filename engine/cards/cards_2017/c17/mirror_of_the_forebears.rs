// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror of the Forebears {2}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! {1}: Until end of turn, this artifact becomes a copy of target creature you control of the
//! chosen type, except it's an artifact in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorOfTheForebears
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Chosen(ChosenKind::CreatureType),
                ]),
            ))
            .effect(&Effect::BecomeCopy {
                objects: this(),
                of: target(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MIRROR: &str = Card::MirrorOfTheForebears;
    const AUTOMATON: &str = Card::AdaptiveAutomaton;
    const ELVES: &str = Card::LlanowarElves;
    const BOARD: &[&str] = &[
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        ELVES,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling 2017-08-25: the copied ability that reads "the chosen creature type" has no
        // choice made, whatever Mirror of the Forebears chose (see CR 607.2d). Its own choice
        // is back once the copy ends.
        Scenario::new("a copied Adaptive Automaton has no chosen type")
            .interaction(&[AUTOMATON, ELVES])
            .battlefield(P0, BOARD)
            .hand(P0, &[MIRROR, AUTOMATON])
            .actions(&[
                ME.casts(MIRROR),
                Resolve,
                ME.chooses_named("Elf"),
                ME.casts(AUTOMATON),
                Resolve,
                ME.chooses_named("Elf"),
                ME.pt(ELVES, 2, 2),
                ME.activates(MIRROR, 1),
                ME.targets(AUTOMATON),
                Resolve,
                ME.controls(AUTOMATON, 2),
                // The copy gives Llanowar Elves no second +1/+1.
                ME.pt(ELVES, 2, 2),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                ME.passes(),
                ME.done_attacking(),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::Upkeep,
                },
                ME.activates(MIRROR, 1),
                ME.targets(ELVES),
                Resolve,
                ME.controls(ELVES, 2),
            ]),
        // The second ability is still Mirror of the Forebears's own, so it reads that choice
        // though the first has made the artifact a copy (see CR 607.2d).
        Scenario::new("a second activation still reads the chosen type once it is a copy")
            .interaction(&[AUTOMATON, ELVES])
            .battlefield(P0, BOARD)
            .hand(P0, &[MIRROR, AUTOMATON])
            .actions(&[
                ME.casts(MIRROR),
                Resolve,
                ME.chooses_named("Elf"),
                ME.casts(AUTOMATON),
                Resolve,
                ME.chooses_named("Elf"),
                ME.activates(MIRROR, 1),
                ME.targets(ELVES),
                ME.activates(MIRROR, 1),
                ME.targets(AUTOMATON),
                Resolve,
                Resolve,
                ME.controls(ELVES, 2),
            ]),
    ];
}
