// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Leo & Shredder {W}{B}
//! Legendary Creature — Mutant Ninja Turtle Human, 1/3
//!
//! Sneak {W}{B}
//! Attacking Ninjas you control have deathtouch.
//! Whenever Dark Leo & Shredder deal combat damage to a player, create a 1/1 black Ninja creature
//! token. Then if you control five or more Ninjas, that player loses half their life, rounded up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dark Leo & Shredder
static NINJA: CardDef = Token::NinjaToken.card();

pub static CARD: CardDef = Printed::DarkLeoShredder
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Attacking,
                Filter::Subtype(Subtype::Ninja),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            create_tokens(you(), &NINJA, 1),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Ninja),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(5),
                ),
                &Effect::LoseLife {
                    player: that_player(),
                    amount: Amount::Half {
                        of: &Amount::Life(that_player()),
                        round_up: true,
                    },
                },
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{W}{B}"))])
    .card()
    .creating(&[&NINJA]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LEO: &str = Card::DarkLeoShredder;
    const NINJA_TOKEN: &str = "Ninja Token";

    pub const SCENARIOS: &[Scenario] = &[
        // The damage leaves 19 life, and half of that rounds up to 10.
        Scenario::new("With five Ninjas the damaged player loses half their life, rounded up")
            .permanents(
                P0,
                &[
                    Permanent::token(NINJA_TOKEN),
                    Permanent::token(NINJA_TOKEN),
                    Permanent::token(NINJA_TOKEN),
                ],
            )
            .battlefield(P0, &[LEO])
            .actions(&[
                ME.attacks_with(LEO),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(NINJA_TOKEN, 4),
                THEM.life(9),
            ]),
    ];
}
