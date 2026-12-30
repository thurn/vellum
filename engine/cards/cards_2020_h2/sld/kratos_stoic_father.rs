// Generated from the card store by `just card header`: notes go below the end marker.
//! Kratos, Stoic Father {2}{R}{W}
//! Legendary Creature — God Warrior, 4/4
//!
//! Whenever you attack with one or more Gods and whenever a God dies, you get an experience
//! counter.
//! At the beginning of your end step, put a number of +1/+1 counters on target creature equal to
//! the number of experience counters you have.
//! Partner—Father & son (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const A_GOD_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::Subtype(Subtype::God)),
);
const ATTACK_WITH_GODS_OR_A_GOD_DIES: Trigger =
    Trigger::attack_with(Players::You, Filter::Subtype(Subtype::God), Declared::ANY)
        .also(&A_GOD_DIES);

pub static CARD: CardDef = Printed::KratosStoicFather
    .abilities(&[
        Ability::triggered(&ATTACK_WITH_GODS_OR_A_GOD_DIES).effect(&add_player_counters(
            you(),
            CounterKind::Experience,
            1,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::creature())
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::PlayerCounters(Players::You, CounterKind::Experience),
            }),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Father & son")),
    ])
    .wordings(&[Wording::of(1).says_number_of()])
    .card();
