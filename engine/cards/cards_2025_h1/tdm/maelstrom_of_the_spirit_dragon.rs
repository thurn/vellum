// Generated from the card store by `just card header`: notes go below the end marker.
//! Maelstrom of the Spirit Dragon
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a Dragon spell or an Omen spell.
//! {4}, {T}, Sacrifice this land: Search your library for a Dragon card, reveal it, put it into
//! your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DRAGON_OR_OMEN: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Subtype(Subtype::Omen),
    ]),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::MaelstromOfTheSpiritDragon
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&DRAGON_OR_OMEN),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &search(you(), Filter::Subtype(Subtype::Dragon), Found::RevealToHand),
        ),
    ])
    .card();
