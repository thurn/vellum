// Generated from the card store by `just card header`: notes go below the end marker.
//! Bereaved Survivor {2}{W}
//! Creature — Human Peasant, 2/1
//!
//! When another creature you control dies, transform this creature.
//!
//! Dauntless Avenger
//! Creature — Human Soldier, 3/2
//!
//! Whenever this creature attacks, return target creature card with mana value 2 or less from your
//! graveyard to the battlefield tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ANOTHER_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::Another(Filter::All(&[Filter::Types(Types::CREATURE), yours()])),
);

const SMALL_DEAD: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Owned(&Players::You),
    mana_value_at_most(2),
]);

pub static CARD: CardDef = card_with_shape(
    Card::BereavedSurvivor,
    PrintedShape::BereavedSurvivor,
    &[
        Printed::BereavedSurvivor
            .abilities(&[Ability::triggered(&ANOTHER_DIES).effect(&transform(this()))]),
        Printed::DauntlessAvenger.abilities(&[Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::graveyard_card(SMALL_DEAD))
            .effect(&put_onto_battlefield(&PutOnto {
                tapped: true,
                attacking: Arrival::attacking(Players::EachOpponent).attacking,
                ..onto_battlefield_under(target(), you())
            }))]),
    ],
);
