// Generated from the card store by `just card header`: notes go below the end marker.
//! Jasmine Dragon Tea Shop
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast an Ally spell or activate an
//! ability of an Ally source.
//! {5}, {T}: Create a 1/1 white Ally creature token.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Jasmine Dragon Tea Shop
static ALLY: CardDef = Token::AllyToken.card();

static ALLIES: ManaRestriction = ManaRestriction {
    cast: Filter::Subtype(Subtype::Ally),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&Filter::Subtype(Subtype::Ally)),
    rider: None,
};

pub static CARD: CardDef = Printed::JasmineDragonTeaShop
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ALLIES),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &ALLY,
            1,
        )),
    ])
    .card()
    .creating(&[&ALLY]);
