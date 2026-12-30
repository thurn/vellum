// Generated from the card store by `just card header`: notes go below the end marker.
//! Treva, the Renewer {3}{G}{W}{U}
//! Legendary Creature — Dragon, 6/6
//!
//! Flying
//! Whenever Treva deals combat damage to a player, you may pay {2}{W}. If you do, choose a color,
//! then you gain 1 life for each permanent of that color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrevaTheRenewer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay_cost(you(), Cost::mana(mana("{2}{W}"))),
            if_then(
                if_you_do(),
                &sequence(&[
                    choose_value(you(), ChosenKind::Color),
                    Effect::GainLife {
                        player: you(),
                        amount: Amount::Count(&permanents(Filter::Chosen(ChosenKind::Color))),
                    },
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TREVA: &str = Card::TrevaTheRenewer;

    pub const SCENARIOS: &[Scenario] = &[
        // Treva and both players' Bears are green.
        Scenario::new("the chosen color counts every player's permanents")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(
                P0,
                &[
                    TREVA,
                    Prop::GreenCreature,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.attacks_with(TREVA),
                ME.done_attacking(),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.yes(),
                ME.chooses_color(Colors::GREEN),
                THEM.life(14),
                ME.life(23),
            ]),
    ];
}
