// Generated from the card store by `just card header`: notes go below the end marker.
//! Karolina Dean, Runaway {3}{R}
//! Legendary Creature — Alien Hero, 3/3
//!
//! Flying
//! At the beginning of your first main phase, add {W}{U}{B}{R}{G}. This mana can't be spent to cast
//! spells from your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NOT_FROM_HAND: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::OUTSIDE_HAND,
    also: AlsoPays::Everything,
    rider: None,
};

const fn one(color: ManaColor) -> Effect {
    add_restricted_mana_of_kind(you(), color, Amount::Fixed(1), &NOT_FROM_HAND)
}

pub static CARD: CardDef = Printed::KarolinaDeanRunaway
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[
                one(ManaColor::White),
                one(ManaColor::Blue),
                one(ManaColor::Black),
                one(ManaColor::Red),
                one(ManaColor::Green),
            ]),
        ),
    ])
    .card();
