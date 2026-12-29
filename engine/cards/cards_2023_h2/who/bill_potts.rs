// Generated from the card store by `just card header`: notes go below the end marker.
//! Bill Potts {3}{R}
//! Legendary Creature — Human, 2/4
//!
//! Whenever you cast an instant or sorcery spell that targets only Bill Potts or activate an
//! ability that targets only Bill Potts, copy that spell or ability. You may choose new targets for
//! the copy. This ability triggers only once each turn.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THIS: Recipients = Recipients::Permanents(Objects::This);

const TARGETS_ONLY_THIS: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        instant_or_sorcery(),
        Filter::Targets {
            what: &THIS,
            only: true,
        },
    ]),
)
.also(&Trigger::activates_targeting_only(Players::You, &THIS));

pub static CARD: CardDef = Printed::BillPotts
    .abilities(&[
        Ability::triggered(&TARGETS_ONLY_THIS)
            .triggers_once_each_turn()
            .effect(&copy_spell(Objects::TriggeredOn)),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
