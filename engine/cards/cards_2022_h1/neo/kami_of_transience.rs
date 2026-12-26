// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Transience {1}{G}
//! Creature — Spirit, 2/2
//!
//! Trample
//! Whenever you cast an enchantment spell, put a +1/+1 counter on this creature.
//! At the beginning of each end step, if an enchantment was put into your graveyard from the
//! battlefield this turn, you may return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfTransience
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
                        &Filter::Types(Types::ENCHANTMENT),
                        Some(Zone::Battlefield),
                    )),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&may(you(), &Effect::ReturnToHand(this())))
            .in_graveyard(),
    ])
    .card();
