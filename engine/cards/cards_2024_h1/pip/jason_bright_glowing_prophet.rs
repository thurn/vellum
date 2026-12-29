// Generated from the card store by `just card header`: notes go below the end marker.
//! Jason Bright, Glowing Prophet {2}{U}
//! Legendary Creature — Zombie Mutant Advisor, 2/3
//!
//! Whenever a Zombie or Mutant you control dies, if its power was different from its base power,
//! draw a card.
//! Come Fly With Me — {2}, Sacrifice a creature: Put a +1/+1 counter on target creature you
//! control. It gains flying until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static ZOMBIE_OR_MUTANT_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Zombie),
            Filter::Subtype(Subtype::Mutant),
        ]),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::JasonBrightGlowingProphet
    .abilities(&[
        Ability::triggered(&ZOMBIE_OR_MUTANT_DIES)
            .only_if(&Condition::Not(&Condition::Compare(
                Amount::Power(Objects::TriggeredOn),
                Comparison::Equal,
                Amount::BasePower(Objects::TriggeredOn),
            )))
            .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .flavor_words(&[FlavorWord::new(1, "Come Fly With Me")])
    .card();
