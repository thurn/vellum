// Generated from the card store by `just card header`: notes go below the end marker.
//! Ertai Resurrected {2}{U}{B}
//! Legendary Creature — Phyrexian Human Wizard, 3/2
//!
//! Flash
//! When Ertai Resurrected enters, choose up to one —
//! • Counter target spell, activated ability, or triggered ability. Its controller draws a card.
//! • Destroy another target creature or planeswalker. Its controller draws a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose(
    ModeCount::up_to(&Amount::Fixed(1), 2),
    &[
        Mode::new(
            &sequence(&[counter(target()), draw(controller_of(target()), 1)]),
            &[TargetSpec::spell_or_ability()],
        ),
        Mode::new(
            &sequence(&[destroy(target()), draw(controller_of(target()), 1)]),
            &[TargetSpec::permanent(Filter::AnyOf(&[
                creature(),
                Filter::Types(Types::PLANESWALKER),
            ]))
            .other()],
        ),
    ],
);

pub static CARD: CardDef = Printed::ErtaiResurrected
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODAL)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Ertai's trigger counters the opponent's Strip Mine ability, and they draw the card.
        Scenario::new("Ertai Resurrected counters an ability and its controller draws")
            .interaction(&[Card::StripMine])
            .battlefield(
                P0,
                &[Card::Island, Card::Plains, Card::Swamp, Card::Island],
            )
            .hand(P0, &[Card::ErtaiResurrected])
            .battlefield(P1, &[Card::StripMine])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.activates(Card::StripMine, 1),
                THEM.targets(Card::Plains),
                ME.casts(Card::ErtaiResurrected),
                Resolve,
                ME.chooses_number(0),
                Resolve,
                stack(0),
                ME.controls(Card::Plains, 1),
                THEM.has_cards(Zone::Hand, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
