// Generated from the card store by `just card header`: notes go below the end marker.
//! Wurmcalling {X}{G}
//! Sorcery
//!
//! Buyback {2}{G} (You may pay an additional {2}{G} as you cast this spell. If you do, put this
//! card into your hand as it resolves.)
//! Create an X/X green Wurm creature token.
// End of the generated card header.
// Provisional (unread 0caf93b72856, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;
static WURM: CardDef = unprinted_token(
    "Wurm Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Wurm]),
    Colors::GREEN,
    Some((0, 0)),
)
.abilities(&[Ability::sized_by_x()])
.card();
static SIZED_WURM: SizedTokens = SizedTokens {
    player: you(),
    token: &WURM,
    count: Amount::Fixed(1),
    size: Amount::X,
};

pub static CARD: CardDef = Printed::Wurmcalling
    .abilities(&[Ability::spell().effect(&Effect::CreateSizedTokens(&SIZED_WURM))])
    .casting(&[CastingOption::Buyback(mana("{2}{G}"))])
    .card()
    .creating(&[&WURM]);
