// Generated from the card store by `just card header`: notes go below the end marker.
//! Arni Metalbrow {2}{R}
//! Legendary Creature — Human Berserker, 3/3
//!
//! Whenever a creature you control attacks or enters attacking, you may pay {1}{R}. If you do, you
//! may put a creature card with mana value less than that creature's mana value from your hand onto
//! the battlefield tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Defenders, Subject, TriggerEvent};

/// "A creature card with mana value less than that creature's mana value", of the creature that
/// attacks or entered attacking.
const SMALLER: Filter = Filter::All(&[
    creature(),
    Filter::stat(
        Stat::ManaValue,
        Comparison::LessThan,
        StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
    ),
]);

static PAY_TO_PUT: Effect = sequence(&[
    may_pay(you(), mana("{1}{R}")),
    if_then(
        if_you_do(),
        &sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &Players::You, SMALLER),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: true,
                linked: false,
                attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ]),
    ),
]);

pub static CARD: CardDef = Printed::ArniMetalbrow
    .abilities(&[
        Ability::triggered(
            &const { Trigger::of(TriggerEvent::Attacks, Subject::A(creature_you_control())) },
        )
        .effect(&PAY_TO_PUT),
        Ability::triggered(
            &const { Trigger::enters_attacking(Subject::A(creature_you_control())) },
        )
        .effect(&PAY_TO_PUT)
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARNI: &str = Card::ArniMetalbrow;
    const GARRISON: &str = Card::HanweirGarrison;
    const FOUR_MOUNTAINS: &[&str] = &[
        ARNI,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // 2023-05-12: "Putting a creature onto the battlefield attacking as the ability resolves
        // will cause the ability to trigger again. This instance of the ability will consider the
        // mana value of the new creature that entered the battlefield attacking."
        Scenario::new("a creature put onto the battlefield attacking triggers it again")
            .battlefield(P0, FOUR_MOUNTAINS)
            .hand(P0, &[Prop::GreenCreature, Prop::ColorlessCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ARNI),
                advance_to(1, TurnStep::DeclareAttackers),
                stack(1),
                Resolve,
                ME.yes(),
                ME.picks_up_to(Prop::GreenCreature),
                ME.attacking(Prop::GreenCreature, 1),
                ME.tapped(Prop::GreenCreature, 1),
                stack(1),
                Resolve,
                ME.yes(),
                ME.picks_up_to(Prop::ColorlessCreature),
                ME.tapped(Prop::ColorlessCreature, 1),
                advance_to(1, TurnStep::EndOfCombat),
                // Arni's 3 and the green creature's 2, which attacked too.
                THEM.life(15),
            ]),
        Scenario::new("a creature card with the attacker's own mana value stays in hand")
            .battlefield(P0, FOUR_MOUNTAINS)
            .hand(P0, &[Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ARNI),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                ME.yes(),
                stack(0),
                ME.has(Zone::Hand, Prop::Flier, 1),
            ]),
        // Tokens that enter attacking trigger it, each of them, and never "attack".
        Scenario::new("each token that enters attacking triggers it")
            .interaction(&[GARRISON])
            .battlefield(P0, &[ARNI, GARRISON])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GARRISON),
                ME.done_attacking(),
                // Arni's trigger on the attack goes on the stack first and resolves last.
                ME.chooses(DecisionKind::TriggerOrder, ARNI),
                stack(2),
                Resolve,
                stack(3),
            ]),
    ];
}
