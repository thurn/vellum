// Generated from the card store by `just card header`: notes go below the end marker.
//! Sliver Hive
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a Sliver spell.
//! {5}, {T}: Create a 1/1 colorless Sliver creature token. Activate only if you control a Sliver.
// End of the generated card header.
// Provisional (unread 344b4a924141, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sliver Hive
static SLIVER: CardDef = Token::SliverToken.card();

pub static CARD: CardDef = Printed::SliverHive
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Subtype(Subtype::Sliver),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Sliver),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &SLIVER, 1)),
    ])
    .card()
    .creating(&[&SLIVER]);
