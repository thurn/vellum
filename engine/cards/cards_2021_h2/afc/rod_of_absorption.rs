// Generated from the card store by `just card header`: notes go below the end marker.
//! Rod of Absorption {2}{U}
//! Artifact
//!
//! Whenever a player casts an instant or sorcery spell, exile it instead of putting it into a
//! graveyard as it resolves.
//! {X}, {T}, Sacrifice this artifact: You may cast any number of spells from among cards exiled
//! with this artifact with total mana value X or less without paying their mana costs.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RodOfAbsorption
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, instant_or_sorcery())).effect(
            &Effect::Keyword(&KeywordEffect::ExileOnResolve(Objects::TriggeredOnIn(
                Zone::Stack,
            ))),
        ),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &may_cast_any_number_within_x(you(), Objects::ExiledWithThis),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
