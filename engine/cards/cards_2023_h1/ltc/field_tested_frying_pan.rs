// Generated from the card store by `just card header`: notes go below the end marker.
//! Field-Tested Frying Pan {2}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a Food token, then create a 1/1 white Halfling creature token
//! and attach this Equipment to it.
//! Equipped creature has "Whenever you gain life, this creature gets +X/+X until end of turn, where
//! X is the amount of life you gained."
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Field-Tested Frying Pan
use crate::tokens::FOOD;
static HALFLING: CardDef = Token::HalflingToken.card();

pub static CARD: CardDef = Printed::FieldTestedFryingPan
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &FOOD, 1),
            create_tokens(you(), &HALFLING, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::triggered(&Trigger::YOU_GAIN_LIFE)
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::pt_by(
                &Amount::Carried,
                &Amount::Carried,
                PtSigns::Plus,
            )],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::And])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card()
    .creating(&[&FOOD, &HALFLING]);
