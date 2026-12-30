// Generated from the card store by `just card header`: notes go below the end marker.
//! Kibo, Uktabi Prince {2}{G}
//! Legendary Creature — Monkey Noble, 2/2
//!
//! {T}: Each player creates a colorless artifact token named Banana with "{T}, Sacrifice this
//! token: Add {R} or {G}. You gain 2 life."
//! Whenever an artifact an opponent controls is put into a graveyard from the battlefield, put a
//! +1/+1 counter on each creature you control that's an Ape or a Monkey.
//! Whenever Kibo attacks, defending player sacrifices an artifact of their choice.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BANANA: CardDef = unprinted_token(
    "Banana",
    Supertypes::NONE,
    Types::ARTIFACT,
    Subtypes::NONE,
    Colors::NONE,
    None,
)
.abilities(&[Ability::mana_then(
    tap_and_sacrifice(),
    &sequence(&[
        add_mana(
            you(),
            ManaSet {
                colors: 0b01_1000,
                amount: 1,
            },
        ),
        gain_life(you(), 2),
    ]),
)])
.card();
const OPPONENT_ARTIFACT_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::KiboUktabiPrince
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&create_tokens(each_player(), &BANANA, 1)),
        Ability::triggered(&OPPONENT_ARTIFACT_DIES).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Ape),
                    Filter::Subtype(Subtype::Monkey),
                ]),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        whenever_attacks(&sacrifice_chosen(
            defending_player(),
            Filter::Types(Types::ARTIFACT),
            1,
        )),
    ])
    .card()
    .creating(&[&BANANA]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KIBO: &str = Card::KiboUktabiPrince;
    const BOTH: &str = Card::WoodlandChangeling;

    pub const SCENARIOS: &[Scenario] = &[
        // A changeling is both an Ape and a Monkey and gets one counter. An Ape and a Monkey
        // each get one, and a Bear gets none.
        Scenario::new("Kibo counts each Ape or Monkey once when an opponent's artifact dies")
            .battlefield(P0, &[KIBO, BOTH, Card::KirdApe, Prop::GreenCreature])
            .battlefield(P1, &[Prop::ColorlessCreature])
            .interaction(&[Card::WoodlandChangeling, Card::KirdApe])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KIBO),
                ME.done_attacking(),
                Resolve,
                Resolve,
                ME.counters(KIBO, CounterKind::PlusOne, 1),
                ME.counters(BOTH, CounterKind::PlusOne, 1),
                ME.counters(Card::KirdApe, CounterKind::PlusOne, 1),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 0),
            ]),
    ];
}
