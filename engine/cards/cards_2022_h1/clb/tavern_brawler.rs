// Generated from the card store by `just card header`: notes go below the end marker.
//! Tavern Brawler {2}{R}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "At the beginning of your upkeep, exile the top card of your
//! library. This creature gets +X/+0 until end of turn, where X is that card's mana value. You may
//! play that card this turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TavernBrawler
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::ManaValue(Objects::Those),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            ),
            permit_cast(
                you(),
                Objects::ExiledThisWay,
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .card();
