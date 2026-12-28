// Generated from the card store by `just card header`: notes go below the end marker.
//! Welcome the Dead {3}{B}
//! Sorcery
//!
//! Draw two cards, then discard a card and you lose 2 life. Create X tapped 2/2 black Zombie Druid
//! creature tokens, where X is the number of cards that were put into your graveyard from your hand
//! or library this turn.
//! Flashback {5}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Welcome the Dead
static ZOMBIE_DRUID: CardDef = Token::ZombieDruidToken.card();

/// "The number of cards that were put into your graveyard from [`from`] this turn." The card this
/// spell has its controller discard is among them.
const fn put_there(from: Zone) -> Amount {
    Amount::Tally(
        Players::You,
        Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
            &Filter::Not(&Filter::Token),
            Some(from),
        )),
        Span::ThisTurn,
    )
}

pub static CARD: CardDef = Printed::WelcomeTheDead
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        draw(you(), 2),
        discard(you(), 1),
        lose_life(you(), 2),
        create_tokens_arriving(
            you(),
            &ZOMBIE_DRUID,
            Amount::Sum(&put_there(Zone::Hand), &put_there(Zone::Library)),
            Arrival::TAPPED,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::And, Join::Stop])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{B}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ZOMBIE_DRUID]);
