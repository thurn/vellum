// Generated from the card store by `just card header`: notes go below the end marker.
//! Toolcraft Exemplar {W}
//! Creature — Dwarf Artificer, 1/1
//!
//! At the beginning of combat on your turn, if you control an artifact, this creature gets +2/+1
//! until end of turn. If you control three or more artifacts, it also gains first strike until end
//! of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACTS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::ToolcraftExemplar
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&exists(&ARTIFACTS))
            .effect(&sequence(&[
                modify(
                    this(),
                    &[Modification::ModifyPt(2, 1)],
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::Compare(
                        Amount::Count(&ARTIFACTS),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    ),
                    &modify(
                        this(),
                        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();
