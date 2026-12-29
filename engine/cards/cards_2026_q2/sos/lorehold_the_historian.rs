// Generated from the card store by `just card header`: notes go below the end marker.
//! Lorehold, the Historian {3}{R}{W}
//! Legendary Creature — Elder Dragon, 5/5
//!
//! Flying, haste
//! Each instant and sorcery card in your hand has miracle {2}. (You may cast a card for its miracle
//! cost when you draw it if it's the first card you drew this turn.)
//! At the beginning of each opponent's upkeep, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSTANTS_AND_SORCERIES_IN_HAND: LayerSpec = LayerSpec {
    affected: Objects::Everywhere(Filter::All(&[
        yours(),
        Filter::InZone(Zone::Hand),
        instant_or_sorcery(),
    ])),
    condition: None,
    modifications: &[Modification::GrantMiracle(mana("{2}"))],
};

pub static CARD: CardDef = Printed::LoreholdTheHistorian
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::static_ability(&INSTANTS_AND_SORCERIES_IN_HAND),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent)).effect(
            &sequence(&[
                may(you(), &discard(you(), 1)),
                if_then(Condition::Did, &draw(you(), 1)),
            ]),
        ),
    ])
    .card();
