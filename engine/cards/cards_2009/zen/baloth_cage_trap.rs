// Generated from the card store by `just card header`: notes go below the end marker.
//! Baloth Cage Trap {3}{G}{G}
//! Instant — Trap
//!
//! If an opponent had an artifact enter the battlefield under their control this turn, you may pay
//! {1}{G} rather than pay this spell's mana cost.
//! Create a 4/4 green Beast creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Baloth Cage Trap
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::BalothCageTrap
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &BEAST, 1))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Tally(
                Players::EachOpponent,
                Tally::ArtifactsEntered,
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        mana("{1}{G}"),
        &[],
    )])
    .card()
    .creating(&[&BEAST]);
