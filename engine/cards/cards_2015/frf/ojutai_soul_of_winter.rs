// Generated from the card store by `just card header`: notes go below the end marker.
//! Ojutai, Soul of Winter {5}{W}{U}
//! Legendary Creature — Dragon, 5/6
//!
//! Flying, vigilance
//! Whenever a Dragon you control attacks, tap target nonland permanent an opponent controls. That
//! permanent doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAGON_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OjutaiSoulOfWinter
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&DRAGON_ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Permanent)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An attack freezes a tapped noncreature permanent")
                .interaction(&[Card::SolRing])
                .battlefield(P0, &[Card::OjutaiSoulOfWinter])
                .permanents(P1, &[Permanent::new(Card::SolRing).tapped()])
                .library(P1, &[Card::Island, Card::Island])
                .actions(&[
                    ME.attacks_with(Card::OjutaiSoulOfWinter),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.tapped(Card::SolRing, 1),
                ]),
        ];
}
