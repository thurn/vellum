// Generated from the card store by `just card header`: notes go below the end marker.
//! Ore-Rich Stalactite {1}{R}
//! Artifact
//!
//! {T}: Add {R}. Spend this mana only to cast an instant or sorcery spell.
//! Craft with four or more red instant and/or sorcery cards {3}{R}{R} ({3}{R}{R}, Exile this
//! artifact, Exile the four or more from your graveyard: Return this card transformed under its
//! owner's control. Craft only as a sorcery.)
//!
//! Cosmium Catalyst
//! Artifact
//!
//! {1}{R}, {T}: Choose an exiled card used to craft this artifact at random. You may cast that card
//! without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spend this mana only to cast an instant or sorcery spell."
static INSTANTS_AND_SORCERIES: ManaRestriction = ManaRestriction {
    cast: instant_or_sorcery(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = card_with_shape(
    Card::OreRichStalactite,
    PrintedShape::OreRichStalactite,
    &[
        Printed::OreRichStalactite.abilities(&[
            Ability::tap_for_mana(ManaSet::of(ManaColor::Red, 1))
                .spent_only(&INSTANTS_AND_SORCERIES),
            Ability::craft(Cost::of(
                mana("{3}{R}{R}"),
                &CostPart::craft(Chosen::materials(
                    Filter::All(&[Filter::Colors(Colors::RED), instant_or_sorcery()]),
                    Measure::AtLeast(4),
                )),
            )),
        ]),
        Printed::CosmiumCatalyst.abilities(&[Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::TAP],
        ))
        .effect(&sequence(&[
            choose_at_random(Objects::ExiledWithThis),
            may_cast_free(you(), those()),
        ]))]),
    ],
);
