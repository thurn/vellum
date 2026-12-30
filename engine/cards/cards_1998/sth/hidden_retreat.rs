// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Retreat {2}{W}
//! Enchantment
//!
//! Put a card from your hand on top of your library: Prevent all damage that would be dealt by
//! target instant or sorcery spell this turn.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiddenRetreat
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::put_on_top(Filter::Any)]))
            .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
            .effect(&prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::By,
                false,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the damage of the targeted instant is prevented")
                .interaction(&[Card::LightningBolt])
                .battlefield(P0, &[Card::HiddenRetreat])
                .hand(P0, &[Card::Island])
                .battlefield(P1, &[Card::Mountain])
                .hand(P1, &[Card::LightningBolt])
                .actions(&[
                    ME.passes(),
                    THEM.casts(Card::LightningBolt),
                    THEM.targets_player(ME),
                    ME.activates(Card::HiddenRetreat, 0),
                    Resolve,
                    Resolve,
                    ME.life(20),
                    ME.library_top(&[Card::Island]),
                ]),
        ];
}
