// Generated from the card store by `just card header`: notes go below the end marker.
//! Heron-Blessed Geist {4}{W}
//! Creature — Spirit, 3/3
//!
//! Flying
//! {3}{W}, Exile this card from your graveyard: Create two 1/1 white Spirit creature tokens with
//! flying. Activate only if you control an enchantment and only as a sorcery.
// End of the generated card header.
// Provisional (unread f5dd27c181d2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Heron-Blessed Geist
static SPIRIT: CardDef = Token::SpiritTokenW11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::HeronBlessedGeist
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{W}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .only_if(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::ENCHANTMENT),
            Filter::Whose(&Players::You),
            Filter::InZone(Zone::Battlefield),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))
    .in_graveyard()
    .effect(&create_tokens(you(), &SPIRIT, 2))])
    .card()
    .creating(&[&SPIRIT]);
