// Generated from the card store by `just card header`: notes go below the end marker.
//! Villainous Hideout
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a Villain spell or to activate an
//! ability of a Villain source.
//! {3}, {T}: Target Villain you control connives. Activate only as a sorcery. (Draw a card, then
//! discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VillainousHideout
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Subtype(Subtype::Villain),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Subtype(Subtype::Villain)),
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Villain),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&Effect::Keyword(&KeywordEffect::Connive {
                objects: target(),
                count: Amount::Fixed(1),
            })),
    ])
    .card();
