// Generated from the card store by `just card header`: notes go below the end marker.
//! Coram, the Undertaker {1}{B}{R}{G}
//! Legendary Creature — Human Warrior, 0/5
//!
//! Coram gets +X/+0, where X is the greatest power among creature cards in all graveyards.
//! Whenever Coram attacks, each player mills a card.
//! During each of your turns, you may play a land and cast a spell from among cards in graveyards
//! that were put there from libraries this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Cards in graveyards that were put there from libraries this turn."
static FROM_LIBRARIES: EachTurnAmong = EachTurnAmong {
    spells: Filter::Any,
    cards: Filter::PutIntoGraveyardThisTurn {
        from: Some(Zone::Library),
    },
};

pub static CARD: CardDef = Printed::CoramTheUndertaker
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Greatest(
                    Stat::Power,
                    &Objects::All {
                        zone: Zone::Graveyard,
                        filter: Filter::Types(Types::CREATURE),
                    },
                ),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        })
        .where_x(),
        whenever_attacks(&mill(each_player(), 1)),
        Ability::play_from_graveyards_each_turn_among(&FROM_LIBRARIES),
    ])
    .card();
