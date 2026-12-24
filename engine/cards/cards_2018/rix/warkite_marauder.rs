// Generated from the card store by `just card header`: notes go below the end marker.
//! Warkite Marauder {1}{U}
//! Creature — Human Pirate, 2/1
//!
//! Flying
//! Whenever this creature attacks, target creature defending player controls loses all abilities
//! and has base power and toughness 0/1 until end of turn.
// End of the generated card header.
// Provisional (unread ae53091118de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarkiteMarauder
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&modify(
            target(),
            &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
