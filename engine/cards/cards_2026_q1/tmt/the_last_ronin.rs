// Generated from the card store by `just card header`: notes go below the end marker.
//! The Last Ronin {4}{B}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Destroy all creatures.
//! II — Mill four cards. When you do, return target creature card from your graveyard to your hand.
//! III — Whenever a creature you control attacks alone this turn, put three +1/+1 counters on it.
//! It gains trample, lifelink, and indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const YOUR_CREATURE: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::TheLastRonin
    .abilities(&[
        Ability::chapter(1).effect(&destroy(permanents(Filter::Types(Types::CREATURE)))),
        Ability::chapter(2).effect(&sequence(&[mill(you(), 4), reflexive(Condition::Did, 2)])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::chapter(3).effect(&grant_trigger(4)),
        Ability::triggered(
            &const {
                Trigger::attacks_alone(Subject::A(YOUR_CREATURE), Players::You)
                    .until(Duration::EndOfTurn)
            },
        )
        .effect(&sequence(&[
            add_counters(that_card(), CounterKind::PlusOne, 3),
            modify(
                that_card(),
                &[Modification::AddKeywords(
                    Keywords::TRAMPLE
                        .union(Keywords::LIFELINK)
                        .union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RONIN: &str = Card::TheLastRonin;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Milling an empty library returns no creature card")
                .permanents(
                    P0,
                    const { &[Permanent::new(RONIN).counters(CounterKind::Lore, 1)] },
                )
                .graveyard(P0, &[Prop::Vanilla])
                .actions(&[
                    advance_to(3, TurnStep::PrecombatMain),
                    Resolve,
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                    ME.has(Zone::Hand, Prop::Vanilla, 0),
                ]),
        ];
}
