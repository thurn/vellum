// Generated from the card store by `just card header`: notes go below the end marker.
//! Sakashima's Will {3}{U}
//! Sorcery
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Target opponent chooses a creature they control. You gain control of it.
//! • Choose a creature you control. Each other creature you control becomes a copy of that creature
//! until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_CREATURES: Objects = permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::Not(&Filter::OneOf(&those())),
]));

pub static CARD: CardDef = Printed::SakashimasWill
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &sequence(&[
                    choose(
                        target_player(),
                        permanents_controlled_by(
                            &Players::Target(vellum_card::SpecIx::new(0)),
                            creature(),
                        ),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    modify(those(), &[Modification::Control], Duration::Indefinite),
                ]),
                &[TargetSpec::opponent()],
            ),
            Mode::new(
                &sequence(&[
                    choose(
                        you(),
                        permanents(Filter::All(&[creature(), yours()])),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    become_copy(OTHER_CREATURES, those(), Duration::EndOfTurn),
                ]),
                &[],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: exists(&permanents(Filter::All(&[yours(), Filter::Commander]))),
            max: 2,
            optional: true,
        }),
    )])
    .card();
