// Generated from the card store by `just card header`: notes go below the end marker.
//! Forgehammer Centurion {2}{R}
//! Creature — Phyrexian Warrior, 3/2
//!
//! Whenever another creature or artifact you control is put into a graveyard from the battlefield,
//! put an oil counter on this creature.
//! Whenever this creature attacks, you may remove two oil counters from it. When you do, target
//! creature can't block this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
    ])),
);

pub static CARD: CardDef = Printed::ForgehammerCenturion
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Oil, 1)),
        whenever_attacks(&sequence(&[
            if_then(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Oil),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ),
                &may(you(), &remove_counters(this(), CounterKind::Oil, 2)),
            ),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
