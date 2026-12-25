// Generated from the card store by `just card header`: notes go below the end marker.
//! Vohar, Vodalian Desecrator {U}{B}
//! Legendary Creature — Phyrexian Merfolk Wizard, 1/2
//!
//! {T}: Draw a card, then discard a card. If you discarded an instant or sorcery card this way,
//! each opponent loses 1 life and you gain 1 life.
//! {2}, Sacrifice Vohar: You may cast target instant or sorcery card from your graveyard this turn.
//! If that spell would be put into your graveyard, exile it instead. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoharVodalianDesecrator
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            if_then(
                Condition::Is(those(), instant_or_sorcery()),
                &sequence(&[lose_life(each_opponent(), 1), gain_life(you(), 1)]),
            ),
        ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                instant_or_sorcery(),
                yours(),
            ])))
            .effect(&permit_cast(
                you(),
                target(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.exiled_instead(),
            )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop, Join::And])])
    .card();
