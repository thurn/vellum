// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinbinding {3}{W}{W}
//! Enchantment
//!
//! Creatures you control get +X/+X, where X is the number of creatures that entered the battlefield
//! under your control this turn.
//! At the beginning of combat on your turn, create a 1/1 green and white Kithkin creature token.
// End of the generated card header.
// Provisional (unread 80c9522a11f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kinbinding
static KITHKIN: CardDef = Token::KithkinToken.card();

pub static CARD: CardDef = Printed::Kinbinding
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Tally(Players::You, Tally::CreaturesEntered, Span::ThisTurn),
                &Amount::Tally(Players::You, Tally::CreaturesEntered, Span::ThisTurn),
                PtSigns::Plus,
            )],
        })
        .where_x(),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&create_tokens(you(), &KITHKIN, 1)),
    ])
    .card()
    .creating(&[&KITHKIN]);
