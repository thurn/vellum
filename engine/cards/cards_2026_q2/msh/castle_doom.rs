// Generated from the card store by `just card header`: notes go below the end marker.
//! Castle Doom
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast an artifact spell.
//! {3}, {T}, Sacrifice an artifact: Create a 3/3 colorless Robot Villain artifact creature token
//! named Doombot. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread fedd1a1d9139, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Castle Doom
static DOOMBOT: CardDef = Token::Doombot.card();

pub static CARD: CardDef = Printed::CastleDoom
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
            ],
        ))
        .as_a_sorcery()
        .effect(&create_tokens(you(), &DOOMBOT, 1)),
    ])
    .card()
    .creating(&[&DOOMBOT]);
