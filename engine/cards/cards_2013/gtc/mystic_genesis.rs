// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Genesis {2}{G}{U}{U}
//! Instant
//!
//! Counter target spell. Create an X/X green Ooze creature token, where X is that spell's mana
//! value.
// End of the generated card header.
// Provisional (unread b00b1fa5d2a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mystic Genesis
use vellum_card::SizedTokens;
static OOZE: CardDef = Token::OozeToken.abilities(&[Ability::sized_by_x()]).card();
static SIZED_OOZE: SizedTokens = SizedTokens {
    player: you(),
    token: &OOZE,
    count: Amount::Fixed(1),
    size: Amount::ManaValue(target()),
};

pub static CARD: CardDef = Printed::MysticGenesis
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            Effect::CreateSizedTokens(&SIZED_OOZE),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card()
    .creating(&[&OOZE]);
