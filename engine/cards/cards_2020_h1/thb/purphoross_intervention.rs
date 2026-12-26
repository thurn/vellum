// Generated from the card store by `just card header`: notes go below the end marker.
//! Purphoros's Intervention {X}{R}
//! Sorcery
//!
//! Choose one —
//! • Create an X/1 red Elemental creature token with trample and haste. Sacrifice it at the
//! beginning of the next end step.
//! • Purphoros's Intervention deals twice X damage to target creature or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEMENTAL: CardDef = Token::ElementalToken
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .abilities(&[Ability::power_sized_by_x()])
    .card();

pub static CARD: CardDef = Printed::PurphorossIntervention
    .abilities(&[
        Ability::modal(&Modal::choose_one(&[
            Mode::new(
                &sequence(&[
                    Effect::CreateSizedTokens(&SizedTokens {
                        player: Players::You,
                        token: &ELEMENTAL,
                        count: Amount::Fixed(1),
                        size: Amount::X,
                    }),
                    delay_with(1, those()),
                ]),
                &[],
            ),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Times(2, &Amount::X),
                },
                &[TargetSpec::permanent(Filter::Types(
                    Types::CREATURE.union(Types::PLANESWALKER),
                ))],
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Purphoros's Intervention makes an X/1 Elemental for one turn")
            .hand(P0, &[Card::PurphorossIntervention])
            .battlefield(P0, &[Card::Mountain; 4])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::PurphorossIntervention),
                mode(0),
                ME.x(3),
                Resolve,
                ME.token_pt("Elemental Token", 3, 1),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls("Elemental Token", 0),
            ]),
        Scenario::new("Purphoros's Intervention deals twice X damage")
            .hand(P0, &[Card::PurphorossIntervention])
            .battlefield(P0, &[Card::Mountain; 2])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::PurphorossIntervention),
                mode(1),
                ME.x(1),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
            ]),
    ];
}
