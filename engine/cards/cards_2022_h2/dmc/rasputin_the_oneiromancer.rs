// Generated from the card store by `just card header`: notes go below the end marker.
//! Rasputin, the Oneiromancer {1}{W}{U}
//! Legendary Creature — Human Wizard, 4/1
//!
//! When Rasputin enters, put a dream counter on it for each opponent you have. Each opponent
//! creates a 1/1 red Goblin creature token.
//! {T}, Remove one or more dream counters from Rasputin: Add that much {C}.
//! {T}, Remove a dream counter from Rasputin: Create a 2/2 white Knight creature token with
//! protection from red.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Rasputin, the Oneiromancer
static GOBLIN: CardDef = Token::GoblinToken.card();
static KNIGHT: CardDef = Token::KnightToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();

pub static CARD: CardDef = Printed::RasputinTheOneiromancer
    .abilities(&[
        when_enters(&sequence(&[
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Dream,
                count: Amount::PlayerCount(Players::EachOpponent),
            },
            create_tokens(each_opponent(), &GOBLIN, 1),
        ])),
        Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::remove_any_number(CounterKind::Dream),
            ]),
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Paid(PaidAmount::CountersPaid),
            )],
        )
        .x_not_zero(),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Dream),
        ]))
        .effect(&create_tokens(you(), &KNIGHT, 1)),
    ])
    .card()
    .creating(&[&GOBLIN, &KNIGHT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RASPUTIN: &str = Card::RasputinTheOneiromancer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Rasputin enters with a dream counter and the opponent gets a Goblin")
            .battlefield(P0, &[Card::Plains, Card::Island, Card::Island])
            .hand(P0, &[RASPUTIN])
            .actions(&[
                ME.casts(RASPUTIN),
                Resolve,
                Resolve,
                ME.counters(RASPUTIN, CounterKind::Dream, 1),
                THEM.controls("Goblin Token", 1),
            ]),
        Scenario::new("Removing dream counters adds that much mana")
            .permanents(
                P0,
                &[Permanent::new(RASPUTIN).counters(CounterKind::Dream, 2)],
            )
            .actions(&[
                ME.activates(RASPUTIN, 1),
                // "One or more": 1 and 2 are offered, never 0.
                ME.deciding(DecisionKind::X, 2),
                ME.x(2),
                ME.mana(ManaColor::Colorless, 2),
                ME.counters(RASPUTIN, CounterKind::Dream, 0),
            ]),
        Scenario::new("Removing one dream counter creates a Knight")
            .permanents(
                P0,
                &[Permanent::new(RASPUTIN).counters(CounterKind::Dream, 2)],
            )
            .actions(&[
                ME.activates(RASPUTIN, 2),
                Resolve,
                ME.counters(RASPUTIN, CounterKind::Dream, 1),
                ME.controls("Knight Token", 1),
            ]),
    ];
}
