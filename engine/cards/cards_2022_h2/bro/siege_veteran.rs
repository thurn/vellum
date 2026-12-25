// Generated from the card store by `just card header`: notes go below the end marker.
//! Siege Veteran {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! At the beginning of combat on your turn, put a +1/+1 counter on target creature you control.
//! Whenever another nontoken Soldier you control dies, create a 1/1 colorless Soldier artifact
//! creature token.
// End of the generated card header.
// Provisional (unread 27b0091b9cde, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Siege Veteran
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Soldier),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static SOLDIER: CardDef = Token::SoldierTokenC.card();

pub static CARD: CardDef = Printed::SiegeVeteran
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
