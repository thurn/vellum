// Generated from the card store by `just card header`: notes go below the end marker.
//! Morbid Bloom {4}{B}{G}
//! Sorcery
//!
//! Exile target creature card from a graveyard, then create X 1/1 green Saproling creature tokens,
//! where X is the exiled card's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::MorbidBloom
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::graveyard_card(Filter::Types(Types::CREATURE)))
        .effect(&sequence(&[
            exile(target()),
            create_tokens_arriving(
                you(),
                &SAPROLING,
                Amount::Toughness(target()),
                Arrival::NONE,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&SAPROLING]);
