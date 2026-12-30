// Generated from the card store by `just card header`: notes go below the end marker.
//! Mathas, Fiend Seeker {R}{W}{B}
//! Legendary Creature — Vampire, 3/3
//!
//! Menace
//! At the beginning of your end step, put a bounty counter on target creature an opponent controls.
//! For as long as that creature has a bounty counter on it, it has "When this creature dies, each
//! opponent draws a card and gains 2 life."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MathasFiendSeeker
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Bounty, 1),
                modify(
                    target(),
                    &[Modification::grant(0)],
                    Duration::WhileAffectedHas(CounterKind::Bounty),
                ),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[
            (0, Reference::That(ReferenceNoun::Creature)),
            (1, Reference::It),
            (3, Reference::Name),
        ]),
        Wording::of_grant(0).joined(&[Join::And]),
    ])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        draw(each_opponent(), 1),
        gain_life(each_opponent(), 2),
    ]))])
    .card();
