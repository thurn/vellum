// Generated from the card store by `just card header`: notes go below the end marker.
//! Nemata, Grove Guardian {4}{G}{G}
//! Legendary Creature — Treefolk, 4/5
//!
//! {2}{G}: Create a 1/1 green Saproling creature token.
//! Sacrifice a Saproling: Saproling creatures get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread c954a718a8c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nemata, Grove Guardian
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::NemataGroveGuardian
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&create_tokens(you(), &SAPROLING, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Saproling,
        ))]))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Saproling),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&SAPROLING]);
