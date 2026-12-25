// Generated from the card store by `just card header`: notes go below the end marker.
//! Stolen by the Fae {X}{U}{U}
//! Sorcery
//!
//! Return target creature with mana value X to its owner's hand. You create X 1/1 blue Faerie
//! creature tokens with flying.
// End of the generated card header.
// Provisional (unread a4fa33ee0266, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stolen by the Fae
static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::StolenByTheFae
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_is_x()]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            create_tokens_arriving(you(), &FAERIE, Amount::X, Arrival::NONE),
        ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&FAERIE]);
