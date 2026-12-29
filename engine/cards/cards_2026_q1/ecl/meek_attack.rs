// Generated from the card store by `just card header`: notes go below the end marker.
//! Meek Attack {2}{R}
//! Enchantment
//!
//! {1}{R}: You may put a creature card with total power and toughness 5 or less from your hand onto
//! the battlefield. That creature gains haste. At the beginning of the next end step, sacrifice
//! that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SMALL_CREATURE: Filter = Filter::All(&[
    creature(),
    Filter::stat(
        Stat::PowerPlusToughness,
        Comparison::AtMost,
        StatValue::Number(5),
    ),
]);

pub static CARD: CardDef = Printed::MeekAttack
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), SMALL_CREATURE),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            // With no creature put onto the battlefield there is nothing to give haste or
            // sacrifice, so no delayed trigger is created.
            if_then(
                Condition::OnBattlefield(those()),
                &sequence(&[
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::Indefinite,
                    ),
                    delay_with(1, those()),
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Meek Attack puts a small creature with haste and sacrifices it at end step")
            .battlefield(P0, &[Card::MeekAttack, Card::Mountain, Card::Mountain])
            .hand(P0, &[Card::GrizzlyBears])
            .actions(&[
                ME.activates(Card::MeekAttack, 0),
                Resolve,
                ME.picks_up_to(Card::GrizzlyBears),
                ME.controls(Card::GrizzlyBears, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::GrizzlyBears),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
            ]),
        Scenario::new("Meek Attack does not sacrifice a creature blinked before the end step")
            .interaction(&[Card::Cloudshift])
            .battlefield(
                P0,
                &[
                    Card::MeekAttack,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::GrizzlyBears, Card::Cloudshift])
            .actions(&[
                ME.activates(Card::MeekAttack, 0),
                Resolve,
                ME.picks_up_to(Card::GrizzlyBears),
                ME.casts(Card::Cloudshift),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(Card::GrizzlyBears, 1),
            ]),
        Scenario::new("Meek Attack with no eligible creature in hand does nothing")
            .battlefield(P0, &[Card::MeekAttack, Card::Mountain, Card::Mountain])
            .hand(P0, &[Card::HillGiant])
            .actions(&[
                ME.activates(Card::MeekAttack, 0),
                Resolve,
                ME.controls(Card::HillGiant, 0),
                ME.has(Zone::Hand, Card::HillGiant, 1),
            ]),
    ];
}
