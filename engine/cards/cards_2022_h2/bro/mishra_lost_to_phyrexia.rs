// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra, Lost to Phyrexia
//! Legendary Artifact Creature — Phyrexian Artificer, 9/9
//!
//! Whenever Mishra enters or attacks, choose three —
//! • Target opponent discards two cards.
//! • Mishra deals 3 damage to any target.
//! • Destroy target artifact or planeswalker.
//! • Creatures you control gain menace and trample until end of turn.
//! • Creatures you don't control get -1/-1 until end of turn.
//! • Create two tapped Powerstone tokens.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

static CHOOSE_THREE: Modal = Modal::choose(
    ModeCount::exactly(3),
    &[
        Mode::new(&discard(target_player(), 2), &[TargetSpec::opponent()]),
        Mode::new(&deal_damage_to_any_target(3), &[TargetSpec::any_target()]),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(
                Types::ARTIFACT.union(Types::PLANESWALKER),
            ))],
        ),
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(
                    Keywords::MENACE.union(Keywords::TRAMPLE),
                )],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ])),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(&create_tapped_tokens(you(), &POWERSTONE, 2), &[]),
    ],
);

pub static CARD: CardDef = card_with_shape(
    Card::MishraLostToPhyrexia,
    PrintedShape::MishraLostToPhyrexia,
    &[Printed::MishraLostToPhyrexia.abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&CHOOSE_THREE),
        Ability::triggered(&Trigger::ATTACKS)
            .choosing(&CHOOSE_THREE)
            .in_paragraph_before(),
    ])],
)
.creating(&[&POWERSTONE]);
