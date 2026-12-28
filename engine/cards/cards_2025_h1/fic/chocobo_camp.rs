// Generated from the card store by `just card header`: notes go below the end marker.
//! Chocobo Camp
//! Land
//!
//! This land enters tapped unless you control a legendary creature.
//! {T}: Add {G}. When you next cast a Bird creature spell this turn, it enters with an additional
//! +1/+1 counter on it.
//! {2}{G}{G}, {T}: Create a 2/2 green Bird creature token with "Whenever a land you control enters,
//! this token gets +1/+0 until end of turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const LEGENDARY_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Supertypes(Supertypes::LEGENDARY),
]);
const BIRD_CREATURE: Filter = Filter::All(&[creature(), Filter::Subtype(Subtype::Bird)]);

const LAND_YOU_CONTROL_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[land(), yours()])),
);

static BIRD: CardDef = Token::BirdTokenG
    .abilities(
        &[Ability::triggered(&LAND_YOU_CONTROL_ENTERS).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();

pub static CARD: CardDef = Printed::ChocoboCamp
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &LEGENDARY_CREATURE,
        )),
        Ability::mana_then(
            Cost::part(&CostPart::TAP),
            &sequence(&[add_mana(you(), ManaSet::one(ManaColor::Green)), delay(3)]),
        ),
        Ability::activated(Cost::of(mana("{2}{G}{G}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &BIRD,
            1,
        )),
        Ability::triggered(&const { Trigger::casts(Players::You, BIRD_CREATURE).next_this_turn() })
            .effect(&enters_with_additional(
                Objects::TriggeredOn,
                CounterKind::PlusOne,
                Amount::Fixed(1),
            )),
    ])
    .card()
    .creating(&[&BIRD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAMP: &str = Card::ChocoboCamp;
    const CROW: &str = Card::StormCrow;

    pub const SCENARIOS: &[Scenario] = &[
        // The green mana pays for a Bear, which is no Bird. The Bird spell after it is the next
        // one, and the second Bird spell is not.
        Scenario::new("The next Bird enters with a counter after the mana paid for a Bear")
            .interaction(&[CROW])
            .hand(P0, &[Prop::GreenCreature, CROW, CROW])
            .battlefield(
                P0,
                &[
                    CAMP,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.activates(CAMP, 1),
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 0),
                ME.casts(CROW),
                Resolve,
                Resolve,
                ME.counters(CROW, CounterKind::PlusOne, 1),
                ME.casts(CROW),
                stack(1),
                Resolve,
                ME.controls(CROW, 2),
                ME.counters(CROW, CounterKind::PlusOne, 1),
            ]),
    ];
}
