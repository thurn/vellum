// Generated from the card store by `just card header`: notes go below the end marker.
//! Azlask, the Swelling Scourge {3}
//! Legendary Creature — Eldrazi, 2/2
//!
//! Whenever Azlask or another colorless creature you control dies, you get an experience counter.
//! {W}{U}{B}{R}{G}: Creatures you control get +X/+X until end of turn, where X is the number of
//! experience counters you have. Scions and Spawns you control gain indestructible and annihilator
//! 1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[creature(), yours(), Filter::Colorless])),
);

static EXPERIENCE: Amount = Amount::PlayerCounters(Players::You, CounterKind::Experience);

pub static CARD: CardDef = Printed::AzlaskTheSwellingScourge
    .abilities(&[
        Ability::triggered(&DIES).effect(&add_player_counters(you(), CounterKind::Experience, 1)),
        Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}"))).effect(&sequence(&[
            modify(
                permanents(creature_you_control()),
                &[Modification::plus_pt_by(&EXPERIENCE, &EXPERIENCE)],
                Duration::EndOfTurn,
            ),
            modify(
                permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Scion),
                        Filter::Subtype(Subtype::Spawn),
                    ]),
                    yours(),
                ])),
                &[
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .grants(&[Ability::annihilator(1)])
    .card();
