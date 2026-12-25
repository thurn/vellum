// Generated from the card store by `just card header`: notes go below the end marker.
//! Three Blind Mice {2}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Create a 1/1 white Mouse creature token.
//! II, III — Create a token that's a copy of target token you control.
//! IV — Creatures you control get +1/+1 and gain vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Three Blind Mice
static MOUSE: CardDef = Token::MouseToken.card();

pub static CARD: CardDef = Printed::ThreeBlindMice
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &MOUSE, 1)),
        Ability::chapters::<2, 3>()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Token,
                yours(),
            ])))
            .effect(&create_copy(you(), target())),
        Ability::chapter(4).effect(&modify(
            permanents(Filter::All(&[creature(), yours()])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&MOUSE]);
