// Generated from the card store by `just card header`: notes go below the end marker.
//! Angus Mackenzie {G}{W}{U}
//! Legendary Creature — Human Cleric, 2/2
//!
//! {G}{W}{U}, {T}: Prevent all combat damage that would be dealt this turn. Activate only before
//! the combat damage step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngusMackenzie
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{W}{U}"), &[CostPart::TAP]))
            .only_if(&Condition::All(&[
                during(None, TurnPoint::BeforeStep(TurnStep::FirstStrikeDamage)),
                during(None, TurnPoint::BeforeStep(TurnStep::CombatDamage)),
            ]))
            .effect(&prevent_damage(
                Recipients::Both(
                    Players::EachPlayer,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Any,
                    },
                ),
                Prevention::All,
                None,
                PreventSide::To,
                true,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANGUS: &str = Card::AngusMackenzie;
    const KNIGHT: &str = Card::WhiteKnight;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("It can't be activated in either combat damage step")
                .interaction(&[Card::WhiteKnight])
                .battlefield(
                    P0,
                    &[
                        ANGUS,
                        KNIGHT,
                        Prop::GreenCreature,
                        Card::Forest,
                        Card::Plains,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.passes(),
                    ME.passes(),
                    ME.attacks_with(KNIGHT),
                    ME.attacks_with(Prop::GreenCreature),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::DeclareBlockers),
                    ME.can_activate(ANGUS, true),
                    advance_to(1, TurnStep::FirstStrikeDamage),
                    ME.can_activate(ANGUS, false),
                    advance_to(1, TurnStep::CombatDamage),
                    ME.can_activate(ANGUS, false),
                ]),
        ];
}
