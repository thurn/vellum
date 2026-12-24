// Generated from the card store by `just card header`: notes go below the end marker.
//! Subterranean Tremors {X}{R}
//! Sorcery
//!
//! Subterranean Tremors deals X damage to each creature without flying. If X is 4 or more, destroy
//! all artifacts. If X is 8 or more, create an 8/8 red Lizard creature token.
// End of the generated card header.
// Provisional (unread 87e0634824d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Subterranean Tremors
static LIZARD: CardDef = Token::LizardToken.card();

pub static CARD: CardDef = Printed::SubterraneanTremors
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::X,
        },
        if_then(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(4)),
            &destroy(permanents(Filter::Types(Types::ARTIFACT))),
        ),
        if_then(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(8)),
            &create_tokens(you(), &LIZARD, 1),
        ),
    ]))])
    .card()
    .creating(&[&LIZARD]);
