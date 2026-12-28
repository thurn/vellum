// Generated from the card store by `just card header`: notes go below the end marker.
//! Rewrite History {2}{U}
//! Enchantment — Plan
//!
//! Whenever one or more creatures you control become tapped, draw a card, then discard a card and
//! put a plan counter on this enchantment.
//! When the fourth plan counter is put on this enchantment, sacrifice it. When you do, return up to
//! two target instant and/or sorcery cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RewriteHistory
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::becomes_tapped(vellum_card::Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])))
                .batched()
            },
        )
        .effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            add_counters(this(), CounterKind::Plan, 1),
        ])),
        Ability::triggered(&Trigger::counter_threshold(
            CounterKind::Plan,
            4,
            vellum_card::Subject::This,
        ))
        .effect(&sequence(&[
            sacrifice(this()),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    Filter::Owned(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
