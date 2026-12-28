// Generated from the card store by `just card header`: notes go below the end marker.
//! Shirei, Shizo's Caretaker {4}{B}
//! Legendary Creature — Spirit, 2/2
//!
//! Whenever a creature with power 1 or less is put into your graveyard from the battlefield, you
//! may return that card to the battlefield at the beginning of the next end step if Shirei is still
//! on the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SMALL_CREATURE_OF_YOURS_DIES: Trigger = Trigger::put_into_graveyard_from(
    ZoneSet::BATTLEFIELD,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        power_at_most(1),
    ])),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::ShireiShizosCaretaker
    .abilities(&[
        Ability::triggered(&SMALL_CREATURE_OF_YOURS_DIES).effect(&delay_with(1, that_card())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &if_then(
                Condition::OnBattlefield(this()),
                &may(you(), &return_to_battlefield(carried_object())),
            ),
        ),
    ])
    .card();
