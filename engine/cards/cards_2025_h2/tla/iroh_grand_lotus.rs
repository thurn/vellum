// Generated from the card store by `just card header`: notes go below the end marker.
//! Iroh, Grand Lotus {3}{G}{U}{R}
//! Legendary Creature — Human Noble Ally, 5/5
//!
//! Firebending 2
//! During your turn, each non-Lesson instant and sorcery card in your graveyard has flashback. The
//! flashback cost is equal to that card's mana cost. (You may cast a card from your graveyard for
//! its flashback cost. Then exile it.)
//! During your turn, each Lesson card in your graveyard has flashback {1}.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const LESSON: Filter = Filter::Subtype(Subtype::Lesson);
const YOUR_TURN: Condition = Condition::TurnOf(Players::You);

static FLASHBACK_FOR_MANA_COST: LayerSpec = LayerSpec {
    affected: Objects::Everywhere(Filter::All(&[
        Filter::Not(&LESSON),
        instant_or_sorcery(),
        yours(),
        Filter::InZone(Zone::Graveyard),
    ])),
    condition: Some(YOUR_TURN),
    modifications: &[Modification::GrantFlashback {
        cost: FlashbackCost::ItsManaCost,
    }],
};

static LESSONS_FLASHBACK: LayerSpec = LayerSpec {
    affected: Objects::Everywhere(Filter::All(&[
        LESSON,
        yours(),
        Filter::InZone(Zone::Graveyard),
    ])),
    condition: Some(YOUR_TURN),
    modifications: &[Modification::GrantFlashback {
        cost: FlashbackCost::Generic(1),
    }],
};

pub static CARD: CardDef = Printed::IrohGrandLotus
    .abilities(&[
        firebending(2),
        Ability::static_ability(&FLASHBACK_FOR_MANA_COST),
        Ability::static_ability(&LESSONS_FLASHBACK),
    ])
    .card();
