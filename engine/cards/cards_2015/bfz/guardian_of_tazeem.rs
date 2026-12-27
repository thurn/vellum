// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of Tazeem {3}{U}{U}
//! Creature — Sphinx, 4/5
//!
//! Flying
//! Landfall — Whenever a land you control enters, tap target creature an opponent controls. If that
//! land is an Island, that creature doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_YOU_CONTROL_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GuardianOfTazeem
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&LAND_YOU_CONTROL_ENTERS)
        .landfall()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            if_then(
                Condition::Is(that_card(), Filter::Subtype(Subtype::Island)),
                &skip_next_untap(target()),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Land))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BASE: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::GuardianOfTazeem])
        .battlefield(P1, &[Prop::Vanilla, Prop::Flier]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Guardian of Tazeem: an Island keeps the creature tapped")
            .hand(P0, &[Card::Island])
            .actions(&[
                ME.plays(Card::Island),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                THEM.tapped(Prop::Vanilla, 1),
            ]),
        BASE.titled("Guardian of Tazeem: another land only taps the creature")
            .hand(P0, &[Card::Mountain])
            .actions(&[
                ME.plays(Card::Mountain),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.tapped(Prop::Vanilla, 1),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                THEM.tapped(Prop::Vanilla, 0),
            ]),
    ];
}
