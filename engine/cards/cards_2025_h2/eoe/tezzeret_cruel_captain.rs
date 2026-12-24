// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret, Cruel Captain {3}
//! Legendary Planeswalker — Tezzeret, loyalty 4
//!
//! Whenever an artifact you control enters, put a loyalty counter on Tezzeret.
//! 0: Untap target artifact or creature. If it's an artifact creature, put a +1/+1 counter on it.
//! −3: Search your library for an artifact card with mana value 1 or less, reveal it, put it into
//! your hand, then shuffle.
//! −7: You get an emblem with "At the beginning of combat on your turn, put three +1/+1 counters on
//! target artifact you control. If it's not a creature, it becomes a 0/0 Robot artifact creature."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::TezzeretCruelCaptain
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[Filter::Types(Types::ARTIFACT), yours()])),
        ))
        .effect(&add_counters(this(), CounterKind::Loyalty, 1)),
        Ability::loyalty(0)
            .target(&TargetSpec::permanent(Filter::Types(
                Types::ARTIFACT.union(Types::CREATURE),
            )))
            .effect(&sequence(&[
                Effect::Untap(target()),
                if_then(
                    Condition::Is(
                        target(),
                        Filter::All(&[Filter::Types(Types::ARTIFACT), creature()]),
                    ),
                    &add_counters(target(), CounterKind::PlusOne, 1),
                ),
            ])),
        Ability::loyalty(-3).effect(&search(
            you(),
            Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_most(1)]),
            Found::RevealToHand,
        )),
        Ability::loyalty(-7).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&EMBLEM]);

pub static EMBLEM: CardDef = card(
    "Tezzeret, Cruel Captain Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::You,
    ))
    .target(&TargetSpec::permanent(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        yours(),
    ])))
    .effect(&sequence(&[
        add_counters(target(), CounterKind::PlusOne, 3),
        if_then(
            Condition::Not(&Condition::Is(target(), creature())),
            &modify(
                target(),
                &[
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::AddSubtype(Subtype::Robot),
                    Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                ],
                Duration::Indefinite,
            ),
        ),
    ]))])],
);
