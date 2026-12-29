// Generated from the card store by `just card header`: notes go below the end marker.
//! River Song's Diary {3}
//! Artifact — Book
//!
//! Imprint — Whenever a player casts an instant or sorcery spell from their hand, exile it instead
//! of putting it into a graveyard as it resolves.
//! At the beginning of your upkeep, if there are four or more cards exiled with this artifact,
//! choose one of them at random. You may cast it without paying its mana cost.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_CARDS: Condition = Condition::Compare(
    Amount::Count(&Objects::ExiledWithThis),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::RiverSongsDiary
    .abilities(&[
        Ability::triggered(&Trigger::casts_from(
            Players::EachPlayer,
            instant_or_sorcery(),
            Zone::Hand,
        ))
        .effect(&Effect::Keyword(&KeywordEffect::ExileOnResolve(
            Objects::TriggeredOnIn(Zone::Stack),
        )))
        .imprint(),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&FOUR_CARDS)
            .effect(&sequence(&[
                Effect::ChooseAtRandom(Objects::ExiledWithThis),
                may_cast_free(you(), those()),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();
