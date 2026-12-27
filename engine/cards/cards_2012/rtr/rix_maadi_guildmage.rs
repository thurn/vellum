// Generated from the card store by `just card header`: notes go below the end marker.
//! Rix Maadi Guildmage {B}{R}
//! Creature — Human Shaman, 2/2
//!
//! {B}{R}: Target blocking creature gets -1/-1 until end of turn.
//! {B}{R}: Target player who lost life this turn loses 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RixMaadiGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}{R}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{B}{R}")))
            .target(&TargetSpec::one(
                TargetKind::Player,
                Filter::Whose(&Players::LostLifeThisTurn),
            ))
            .effect(&lose_life(target_player(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Rix Maadi Guildmage drains a player a bolt hit this turn")
                .interaction(&[Card::LightningBolt])
                .battlefield(
                    P0,
                    &[
                        Card::RixMaadiGuildmage,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Swamp,
                    ],
                )
                .hand(P0, &[Card::LightningBolt])
                .actions(&[
                    ME.casts(Card::LightningBolt),
                    ME.targets_player(THEM),
                    Resolve,
                    // Only the player the bolt hit can be chosen, so the engine asks for no target.
                    ME.activates(Card::RixMaadiGuildmage, 1),
                    Resolve,
                    THEM.life(16),
                ]),
        ];
}
