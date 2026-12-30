// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Outpost
//! Land
//!
//! If this land would enter, sacrifice a Plains instead. If you do, put this land onto the
//! battlefield. If you don't, put it into its owner's graveyard.
//! {T}: Add {W}.
//! {1}{W}, {T}: Create a 1/1 white Soldier creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kjeldoran Outpost
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::KjeldoranOutpost
    .abilities(&[
        Ability::replacing(&Replacement::enters_unless(&CostPart::sacrifice(
            Filter::Subtype(Subtype::Plains),
        ))),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &SOLDIER,
            1,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card()
    .creating(&[&SOLDIER]);
