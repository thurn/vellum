// Generated from the card store by `just card header`: notes go below the end marker.
//! Digsite Engineer {2}{W}
//! Creature — Dwarf Artificer, 3/3
//!
//! Whenever you cast an artifact spell, you may pay {2}. If you do, create a 0/0 colorless
//! Construct artifact creature token with "This token gets +1/+1 for each artifact you control."
// End of the generated card header.
// Provisional (unread 7543e860bffd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Digsite Engineer
static CONSTRUCT: CardDef = Token::ConstructToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            PtSigns::Plus,
        )],
    })])
    .card();

pub static CARD: CardDef = Printed::DigsiteEngineer
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&sequence(&[
        may_pay(you(), mana("{2}")),
        if_then(if_you_do(), &create_tokens(you(), &CONSTRUCT, 1)),
    ]))])
    .card()
    .creating(&[&CONSTRUCT]);
