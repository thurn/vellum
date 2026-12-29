// Generated from the card store by `just card header`: notes go below the end marker.
//! The Fantastic Four {R}{G}{W}{U}
//! Legendary Creature — Human Hero, 4/4
//!
//! When The Fantastic Four enter and whenever you cast a spell with power, toughness, or mana value
//! 4, choose one that hasn't been chosen this turn.
//! • Create a 0/4 colorless Wall creature token with defender.
//! • The Fantastic Four deal 3 damage to each opponent.
//! • Put two +1/+1 counters on target creature.
//! • Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WALL: CardDef = Token::WallTokenC04.keywords(Keywords::DEFENDER).card();

static SPELL_4: Filter = Filter::AnyOf(&[
    Filter::stat(Stat::Power, Comparison::Equal, StatValue::Number(4)),
    Filter::stat(Stat::Toughness, Comparison::Equal, StatValue::Number(4)),
    Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::Number(4)),
]);

static MODES: Modal = Modal::choose(
    ModeCount::ONE_UNCHOSEN_THIS_TURN,
    &[
        Mode::new(&create_tokens(you(), &WALL, 1), &[]),
        Mode::new(
            &damage_from(
                this(),
                &Recipients::Players(each_opponent()),
                Amount::Fixed(3),
            ),
            &[],
        ),
        Mode::new(
            &add_counters(target(), CounterKind::PlusOne, 2),
            &[TargetSpec::creature()],
        ),
        Mode::new(&draw(you(), 1), &[]),
    ],
);

pub static CARD: CardDef = Printed::TheFantasticFour
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&MODES),
        Ability::triggered(&const { Trigger::casts(Players::You, SPELL_4) })
            .choosing(&MODES)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&WALL]);
