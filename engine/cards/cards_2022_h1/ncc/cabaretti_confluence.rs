// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabaretti Confluence {3}{R}{G}{W}
//! Sorcery
//!
//! Choose three. You may choose the same mode more than once.
//! • Create a token that's a copy of target creature you control. It gains haste. Sacrifice it at
//! the beginning of the next end step.
//! • Exile target artifact or enchantment.
//! • Creatures target player controls get +1/+1 and gain first strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CREATURES: Objects = permanents_controlled_by(&target_player(), creature());

static COPY_FOR_A_TURN: Effect = sequence(&[
    create_copy(you(), target()),
    modify(
        those(),
        &[Modification::AddKeywords(Keywords::HASTE)],
        Duration::Indefinite,
    ),
    delay_with(1, those()),
]);

pub static CARD: CardDef = Printed::CabarettiConfluence
    .abilities(&[
        Ability::modal(
            &Modal::choose(
                ModeCount::exactly(3),
                &[
                    Mode::new(
                        &COPY_FOR_A_TURN,
                        &[TargetSpec::permanent(creature_you_control())],
                    ),
                    Mode::new(
                        &exile(target()),
                        &[TargetSpec::permanent(Filter::Types(
                            Types::ARTIFACT.union(Types::ENCHANTMENT),
                        ))],
                    ),
                    Mode::new(
                        &modify(
                            THEIR_CREATURES,
                            &[
                                Modification::ModifyPt(1, 1),
                                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                            ],
                            Duration::EndOfTurn,
                        ),
                        &[TargetSpec::player()],
                    ),
                ],
            )
            .repeating(),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
