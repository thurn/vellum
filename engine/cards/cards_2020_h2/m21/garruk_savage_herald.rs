// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk, Savage Herald {4}{G}{G}
//! Legendary Planeswalker — Garruk, loyalty 5
//!
//! +1: Reveal the top card of your library. If it's a creature card, put it into your hand.
//! Otherwise, put it on the bottom of your library.
//! −2: Target creature you control deals damage equal to its power to another target creature.
//! −7: Until end of turn, creatures you control gain "You may have this creature assign its combat
//! damage as though it weren't blocked."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const REVEALED: Objects = top_of_library(&you(), 1);

pub static CARD: CardDef = Printed::GarrukSavageHerald
    .abilities(&[
        Ability::loyalty(1).effect(&sequence(&[
            reveal(REVEALED),
            if_else(
                Condition::Is(those(), creature()),
                &return_to_hand(those()),
                &put_into_library(those(), LibraryPosition::Bottom),
            ),
        ])),
        Ability::loyalty(-2)
            .targeting(&[
                TargetSpec::one(TargetKind::Permanent, creature_you_control()),
                TargetSpec::creature().distinct(),
            ])
            .effect(&damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            )),
        Ability::loyalty(-7).effect(&modify(
            permanents(creature_you_control()),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .grants(&[Ability::rule_change(&assigns_combat_damage(
        Objects::This,
        Assigns::AsThoughUnblocked,
    ))])
    .card();
