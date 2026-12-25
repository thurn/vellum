// Generated from the card store by `just card header`: notes go below the end marker.
//! Sierra, Nuka's Biggest Fan {3}{W}
//! Legendary Creature — Human Citizen, 3/4
//!
//! The Nuka-Cola Challenge — Whenever one or more creatures you control deal combat damage to a
//! player, put a quest counter on Sierra and create a Food token.
//! Whenever you sacrifice a Food, target creature you control gets +X/+X until end of turn, where X
//! is the number of quest counters on Sierra.
// End of the generated card header.
// Provisional (unread 5cb962a7c439, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::SierraNukasBiggestFan
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            add_counters(this(), CounterKind::Quest, 1),
            create_tokens(you(), &FOOD, 1),
        ])),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Food)),
                )
            },
        )
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Counters(Objects::This, CounterKind::Quest),
                &Amount::Counters(Objects::This, CounterKind::Quest),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(0, "The Nuka-Cola Challenge")])
    .card()
    .creating(&[&FOOD]);
