// Generated from the card store by `just card header`: notes go below the end marker.
//! Elspeth Conquers Death {3}{W}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Exile target permanent an opponent controls with mana value 3 or greater.
//! II — Noncreature spells your opponents cast cost {2} more to cast until your next turn.
//! III — Return target creature or planeswalker card from your graveyard to the battlefield. Put a
//! +1/+1 counter or a loyalty counter on it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ElspethConquersDeath
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Whose(&Players::EachOpponent),
                    mana_value_at_least(3),
                ]),
            ))
            .effect(&exile(target())),
        Ability::chapter(2).effect(&change_rule(
            &RuleChange::spell_costs(Players::EachOpponent, noncreature(), SpellCost::More(2)),
            Duration::UntilYourNextTurn,
        )),
        Ability::chapter(3)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                put_onto_battlefield(&PutOnto {
                    objects: target(),
                    under: None,
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
                one_of(&[
                    add_counters(those(), CounterKind::PlusOne, 1),
                    add_counters(those(), CounterKind::Loyalty, 1),
                ]),
            ])),
    ])
    .card();
