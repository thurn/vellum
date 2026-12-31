// Generated from the card store by `just card header`: notes go below the end marker.
//! Aang, A Lot to Learn {2}{G/W}
//! Legendary Creature — Human Avatar Ally, 3/2
//!
//! Aang has vigilance as long as there's a Lesson card in your graveyard.
//! Whenever another creature you control dies, put a +1/+1 counter on Aang.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AangALotToLearn
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Subtype(Subtype::Lesson),
                )),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AANG: &str = Card::AangALotToLearn;
    const LESSON: &str = Card::YipYip;
    const CRYPT: &str = Card::TormodsCrypt;

    pub const SCENARIOS: &[Scenario] = &[
        // Attacking tapped Aang as attackers were declared. Vigilance that comes later is too late.
        Scenario::new("a Lesson that resolves after Aang attacked doesn't untap him")
            .interaction(&[LESSON])
            .battlefield(P0, &[AANG, Card::Plains])
            .hand(P0, &[LESSON])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(AANG),
                ME.tapped(AANG, 1),
                ME.casts(LESSON),
                Resolve,
                ME.has(Zone::Graveyard, LESSON, 1),
                ME.tapped(AANG, 1),
                ME.attacking(AANG, 1),
            ]),
        Scenario::new("a Lesson that resolves before attackers are declared leaves Aang untapped")
            .interaction(&[LESSON])
            .battlefield(P0, &[AANG, Card::Plains])
            .hand(P0, &[LESSON])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.casts(LESSON),
                Resolve,
                ME.passes(),
                ME.attacks_with(AANG),
                ME.tapped(AANG, 0),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
                ME.tapped(AANG, 0),
            ]),
        // Exiling the only Lesson takes vigilance away, which taps nothing.
        Scenario::new("losing the only Lesson after Aang attacked doesn't tap him")
            .interaction(&[LESSON, CRYPT])
            .battlefield(P0, &[AANG])
            .graveyard(P0, &[LESSON])
            .battlefield(P1, &[CRYPT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(AANG),
                ME.tapped(AANG, 0),
                THEM.activates(CRYPT, 0),
                THEM.targets_player(ME),
                ME.has(Zone::Graveyard, LESSON, 0),
                THEM.life(17),
                ME.tapped(AANG, 0),
            ]),
    ];
}
