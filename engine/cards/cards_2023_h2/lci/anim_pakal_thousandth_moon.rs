// Generated from the card store by `just card header`: notes go below the end marker.
//! Anim Pakal, Thousandth Moon {1}{R}{W}
//! Legendary Creature — Human Soldier, 1/2
//!
//! Whenever you attack with one or more non-Gnome creatures, put a +1/+1 counter on Anim Pakal,
//! then create X 1/1 colorless Gnome artifact creature tokens that are tapped and attacking, where
//! X is the number of +1/+1 counters on Anim Pakal.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Anim Pakal, Thousandth Moon
const TRIGGER_0: Trigger = Trigger::attack_with(
    Players::You,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Subtype(Subtype::Gnome)),
    ]),
    Declared::at_least(1),
);
static GNOME: CardDef = Token::GnomeToken.card();

pub static CARD: CardDef = Printed::AnimPakalThousandthMoon
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        create_tokens_arriving(
            you(),
            &GNOME,
            Amount::Counters(Objects::This, CounterKind::PlusOne),
            Arrival::attacking(each_opponent()),
        ),
    ]))])
    .card()
    .creating(&[&GNOME]);
