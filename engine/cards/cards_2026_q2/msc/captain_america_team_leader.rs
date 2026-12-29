// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain America, Team Leader {R}{W}{U}
//! Legendary Creature — Human Soldier Hero, 3/3
//!
//! Whenever another Hero you control enters, it gains vigilance and haste until end of turn. Put a
//! +1/+1 counter on that Hero and a +1/+1 counter on Captain America.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Hero),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CaptainAmericaTeamLeader
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        modify(
            that_card(),
            &[Modification::AddKeywords(
                Keywords::VIGILANCE.union(Keywords::HASTE),
            )],
            Duration::EndOfTurn,
        ),
        add_counters(that_card(), CounterKind::PlusOne, 1),
        add_counters(this(), CounterKind::PlusOne, 1),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::AndShared])
        .refers(&[(0, Reference::It), (1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
