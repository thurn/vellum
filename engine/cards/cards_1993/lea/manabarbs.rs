// Generated from the card store by `just card header`: notes go below the end marker.
//! Manabarbs {3}{R}
//! Enchantment
//!
//! Whenever a player taps a land for mana, this enchantment deals 1 damage to that player.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Manabarbs
    .abilities(&[Ability::triggered(&Trigger::tapped_for_mana(
        vellum_card::Subject::A(Filter::Types(Types::LAND)),
        Players::EachPlayer,
    ))
    .effect(&deal_damage_to(that_player(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Manabarbs triggers separately for both lands tapped to cast Counterspell")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::Manabarbs, Card::Mountain])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P0, &[Prop::ColorlessCreature, Card::LightningBolt])
            .hand(P1, &[Prop::Instant])
            .actions(&[
                ME.casts(Prop::ColorlessCreature),
                ME.passes(),
                THEM.casts(Prop::Instant),
                THEM.life(20),
                Resolve,
                THEM.life(19),
                Resolve,
                THEM.life(18),
                ME.life(20),
                stack(2),
                Resolve,
                ME.has(Zone::Graveyard, Prop::ColorlessCreature, 1),
            ]),
        Scenario::new("Mana from a Mountain pays for a lethal spell before Manabarbs resolves")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::Manabarbs, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .life(P1, 3)
            .actions(&[
                ME.activates(Card::Mountain, 0),
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.life(20),
                wins(ME),
            ]),
    ];
}
