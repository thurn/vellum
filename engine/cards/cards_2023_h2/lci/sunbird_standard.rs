// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunbird Standard {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! Craft with one or more {5} ({5}, Exile this artifact, Exile one or more other permanents you
//! control and/or cards from your graveyard: Return this card transformed under its owner's
//! control. Craft only as a sorcery.)
//!
//! Sunbird Effigy
//! Artifact Creature — Bird Construct, */*
//!
//! Flying, vigilance, haste
//! Sunbird Effigy's power and toughness are each equal to the number of colors among the exiled
//! cards used to craft it.
//! {T}: For each color among the exiled cards used to craft this creature, add one mana of that
//! color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COLORS: Amount = Amount::Distinct(Quality::Color, &Objects::ExiledWithThis);

pub static CARD: CardDef = card_with_shape(
    Card::SunbirdStandard,
    PrintedShape::SunbirdStandard,
    &[
        Printed::SunbirdStandard.abilities(&[
            Ability::tap_for_mana(ManaSet::any_color(1)),
            Ability::craft(Cost::of(
                mana("{5}"),
                &CostPart::craft(Chosen::materials(Filter::Any, Measure::AtLeast(1))),
            )),
        ]),
        Printed::SunbirdEffigy
            .keywords(
                Keywords::FLYING
                    .union(Keywords::VIGILANCE)
                    .union(Keywords::HASTE),
            )
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: None,
                    modifications: &[pt_are(&COLORS, &COLORS)],
                }),
                Ability::mana_of(Cost::TAP, &Term::EACH_EXILED_COLOR),
            ]),
    ],
);
