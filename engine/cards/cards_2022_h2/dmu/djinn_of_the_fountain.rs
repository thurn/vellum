// Generated from the card store by `just card header`: notes go below the end marker.
//! Djinn of the Fountain {4}{U}{U}
//! Creature — Djinn, 4/4
//!
//! Flying
//! Whenever you cast an instant or sorcery spell, choose one —
//! • This creature gets +1/+1 until end of turn.
//! • Exile this creature. Return it to the battlefield under its owner's control at the beginning
//! of the next end step.
//! • Scry 1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DjinnOfTheFountain
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).choosing(
            &Modal::choose_one(&[
                Mode::new(
                    &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
                    &[],
                ),
                Mode::new(&sequence(&[exile(this()), delay_with(1, those())]), &[]),
                Mode::new(&scry(you(), 1), &[]),
            ]),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[
            (1, Reference::Name),
            (2, Reference::It),
            (3, Reference::It),
        ]),
        Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Card))]),
    ])
    .card();
