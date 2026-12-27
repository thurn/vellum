// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpseweft {2}{B}
//! Enchantment
//!
//! {1}{B}, Exile one or more creature cards from your graveyard: Create a tapped X/X black Zombie
//! Horror creature token, where X is twice the number of cards exiled this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HORROR: CardDef = Token::ZombieHorrorToken
    .abilities(&[Ability::sized_by_x()])
    .card();

/// "Twice the number of cards exiled this way", by this activation alone.
const TWICE_THE_EXILED: Amount =
    Amount::Times(2, &Amount::Count(&Objects::Paid(CostAction::Exile)));

static HORRORS: SizedTokens = SizedTokens {
    player: Players::You,
    token: &HORROR,
    count: Amount::Fixed(1),
    size: TWICE_THE_EXILED,
};

pub static CARD: CardDef = Printed::Corpseweft
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::exile_at_least_from_graveyard(creature(), 1)],
    ))
    .effect(&Effect::Bring(Bring::SizedTokensArriving(
        &HORRORS,
        &Arrival::TAPPED,
    )))])
    .card()
    .creating(&[&HORROR]);
