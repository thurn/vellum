// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Mindsinger {1}{U}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! Kicker {1}{R} and/or {1}{G}
//! This creature enters with two +1/+1 counters on it for each time it was kicked.
//! When this creature enters, gain control of target creature with power less than this creature's
//! power for as long as you control this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VodalianMindsinger
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Times(2, &Amount::Paid(PaidAmount::TimesKicked)),
        )),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(Stat::Power, Comparison::LessThan, StatValue::SourcePower),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            )),
    ])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{1}{R}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{1}{G}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Vodalian Mindsinger kicked twice enters as a 6/6 and takes a smaller creature",
    )
    .hand(P0, &[Card::VodalianMindsinger])
    .battlefield(
        P0,
        &[
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Mountain,
            Card::Forest,
        ],
    )
    .battlefield(P1, &[Prop::GreenCreature, Prop::ColorlessCreature])
    .actions(&[
        Action::Cast {
            player: P0,
            card: Card::VodalianMindsinger,
            face: FaceIx::FRONT,
            costs: Castings::only(0).with(1),
        },
        Resolve,
        ME.targets(Prop::GreenCreature),
        Resolve,
        ME.pt(Card::VodalianMindsinger, 6, 6),
        ME.controls(Prop::GreenCreature, 1),
    ])];
}
