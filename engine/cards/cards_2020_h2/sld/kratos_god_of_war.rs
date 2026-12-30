// Generated from the card store by `just card header`: notes go below the end marker.
//! Kratos, God of War {R}{R}{R}
//! Legendary Creature — God Warrior, 2/3
//!
//! Double strike
//! All creatures have haste.
//! At the beginning of each player's end step, Kratos deals damage to that player equal to the
//! number of creatures that player controls that didn't attack this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KratosGodOfWar
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .recipient_first()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::AttackedThisTurn),
                    ]),
                )),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Each player takes damage only for their own creatures that sat back")
                .seats(3)
                .battlefield(P0, &[Card::KratosGodOfWar])
                .battlefield(P1, &[Prop::GreenCreature, Prop::GreenCreature])
                .actions(&[
                    ME.done_attacking(),
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.passes(),
                    THEM.done_attacking(),
                    advance_to(3, TurnStep::Upkeep),
                    ME.life(19),
                    THEM.life(18),
                    Player(P2).life(20),
                ]),
        ];
}
