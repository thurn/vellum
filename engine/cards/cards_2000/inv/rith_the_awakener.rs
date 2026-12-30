// Generated from the card store by `just card header`: notes go below the end marker.
//! Rith, the Awakener {3}{R}{G}{W}
//! Legendary Creature — Dragon, 6/6
//!
//! Flying
//! Whenever Rith deals combat damage to a player, you may pay {2}{G}. If you do, choose a color,
//! then create a 1/1 green Saproling creature token for each permanent of that color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::RithTheAwakener
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay(you(), mana("{2}{G}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    choose_value(you(), ChosenKind::Color),
                    Effect::LinkChosen,
                    create_tokens_arriving(
                        you(),
                        &SAPROLING,
                        Amount::Count(&permanents(Filter::Chosen(ChosenKind::Color))),
                        Arrival::NONE,
                    ),
                ]),
            ),
        ])),
    ])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RITH: &str = Card::RithTheAwakener;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it counts permanents of the chosen color whoever controls them")
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        RITH,
                        Prop::GreenCreature,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .battlefield(P1, &[Prop::GreenCreature])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(RITH),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::CombatDamage),
                    Resolve,
                    ME.yes(),
                    ME.chooses_color(Colors::GREEN),
                    THEM.life(14),
                    ME.controls(Token::SaprolingToken.name, 3),
                ]),
        ];
}
