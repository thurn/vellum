// Generated from the card store by `just card header`: notes go below the end marker.
//! Riveteers Ascendancy {B}{R}{G}
//! Enchantment
//!
//! Whenever you sacrifice a creature, you may return target creature card with lesser mana value
//! from your graveyard to the battlefield tapped. Do this only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LESSER_CREATURE_CARD: TargetSpec = TargetSpec::graveyard_card(Filter::All(&[
    creature(),
    yours(),
    Filter::stat(
        Stat::ManaValue,
        Comparison::LessThan,
        StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
    ),
]));

static RETURN_TAPPED: Effect = put_onto_battlefield(&PutOnto {
    tapped: true,
    ..onto_battlefield(target())
});

pub static CARD: CardDef = Printed::RiveteersAscendancy
    .abilities(&[Ability::triggered(
        &const { Trigger::sacrifices(Players::You, vellum_card::Subject::A(creature())) },
    )
    .target(&LESSER_CREATURE_CARD)
    .effect(&may(you(), &RETURN_TAPPED))
    .do_only_once_each_turn()])
    .card();
