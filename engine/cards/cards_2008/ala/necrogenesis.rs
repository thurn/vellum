// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrogenesis {B}{G}
//! Enchantment
//!
//! {2}: Exile target creature card from a graveyard. Create a 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (unread 4a65aee2faf1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Necrogenesis
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::Necrogenesis
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            exile(target()),
            create_tokens(you(), &SAPROLING, 1),
        ]))])
    .card()
    .creating(&[&SAPROLING]);
