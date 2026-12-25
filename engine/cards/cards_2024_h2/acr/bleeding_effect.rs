// Generated from the card store by `just card header`: notes go below the end marker.
//! Bleeding Effect {2}{W}{B}
//! Enchantment
//!
//! At the beginning of combat on your turn, creatures you control gain flying until end of turn if
//! a creature card in your graveyard has flying. The same is true for first strike, double strike,
//! deathtouch, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creatures you control gain [keyword] until end of turn if a creature card in your
/// graveyard has [keyword]." A macro, since each keyword needs statics of its own.
macro_rules! if_in_graveyard {
    ($keyword:ident) => {
        if_then(
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::All(&[
                        creature(),
                        yours(),
                        Filter::Keywords(Keywords::$keyword),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &const {
                modify(
                    permanents(creature_you_control()),
                    &[Modification::AddKeywords(Keywords::$keyword)],
                    Duration::EndOfTurn,
                )
            },
        )
    };
}

pub static CARD: CardDef = Printed::BleedingEffect
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                if_in_graveyard!(FLYING),
                if_in_graveyard!(FIRST_STRIKE),
                if_in_graveyard!(DOUBLE_STRIKE),
                if_in_graveyard!(DEATHTOUCH),
                if_in_graveyard!(HEXPROOF),
                if_in_graveyard!(INDESTRUCTIBLE),
                if_in_graveyard!(LIFELINK),
                if_in_graveyard!(MENACE),
                if_in_graveyard!(REACH),
                if_in_graveyard!(TRAMPLE),
                if_in_graveyard!(VIGILANCE),
            ]),
        ),
    ])
    .card();
