// Generated from the card store by `just card header`: notes go below the end marker.
//! The Fugitive Doctor {3}{R}{G}
//! Legendary Creature — Time Lord Doctor, 4/4
//!
//! When The Fugitive Doctor enters, investigate.
//! Whenever The Fugitive Doctor attacks, you may sacrifice a Clue. When you do, target instant or
//! sorcery card in your graveyard gains flashback {2}{R}{G} until end of turn. (You may cast that
//! card from your graveyard for its flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::TheFugitiveDoctor
    .abilities(&[
        when_enters(&investigate()),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Clue))]),
            ),
            Effect::Reflexive {
                condition: Some(Condition::Did),
                ability: AbilityIx::new(2),
                carrying: None,
                object: None,
            },
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                instant_or_sorcery(),
                yours(),
            ])))
            .effect(&gain_flashback_paying(target(), mana("{2}{R}{G}"))),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOCTOR: &str = Card::TheFugitiveDoctor;
    const CLUE: &str = "Clue Token";
    const SPELL: &str = Card::Divination;
    const LANDS: &[&str] = &[
        Card::Mountain,
        Card::Forest,
        Card::Island,
        Card::Island,
        Card::Island,
    ];

    /// The cast of the spell for the flashback {2}{R}{G} that the Doctor gives it.
    const GRANTED: Action = Action::Cast {
        player: P0,
        card: SPELL,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_keyed(3),
    };

    /// P0 casts the Doctor, which investigates, and attacks with it on their next turn.
    const fn attacking(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[SPELL])
            .battlefield(P0, LANDS)
            .hand(P0, &[DOCTOR])
            .graveyard(P0, &[SPELL])
            .library(P0, &[Card::Plains; 4])
            .library(P1, &[Card::Plains; 2])
    }

    pub const SCENARIOS: &[Scenario] = &[
        attacking("a card The Fugitive Doctor gives flashback is cast for {2}{R}{G} and exiled")
            .actions(&[
                ME.casts(DOCTOR),
                Resolve,
                Resolve,
                ME.controls(CLUE, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(DOCTOR),
                Resolve,
                ME.picks_up_to(CLUE),
                ME.controls(CLUE, 0),
                Resolve,
                advance_to(3, TurnStep::PostcombatMain),
                GRANTED,
                ME.tapped(Card::Mountain, 1),
                ME.tapped(Card::Forest, 1),
                ME.tapped(Card::Island, 2),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 3),
                ME.has(Zone::Exile, SPELL, 1),
            ]),
        attacking("The Fugitive Doctor's player may keep the Clue").actions(&[
            ME.casts(DOCTOR),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(DOCTOR),
            Resolve,
            ME.done_picking(),
            ME.controls(CLUE, 1),
            stack(0),
        ]),
        Scenario::new("The Fugitive Doctor asks nothing of a player with no Clue")
            .interaction(&[SPELL])
            .battlefield(P0, &[DOCTOR])
            .graveyard(P0, &[SPELL])
            .actions(&[ME.attacks_with(DOCTOR), Resolve, stack(0)]),
    ];
}
