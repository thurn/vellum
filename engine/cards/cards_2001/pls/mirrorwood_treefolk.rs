// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrorwood Treefolk {3}{G}
//! Creature — Treefolk, 2/4
//!
//! {2}{R}{W}: The next time damage would be dealt to this creature this turn, that damage is dealt
//! to any target instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorwoodTreefolk
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{R}{W}")))
        .target(&TargetSpec::any_target())
        .effect(&redirect_next_event_to_this())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The next damage to it is dealt to the target instead")
                .interaction(&[Card::LightningBolt])
                .battlefield(
                    P0,
                    &[
                        Card::MirrorwoodTreefolk,
                        Card::Mountain,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::LightningBolt])
                .actions(&[
                    ME.activates(Card::MirrorwoodTreefolk, 0),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.casts(Card::LightningBolt),
                    ME.targets(Card::MirrorwoodTreefolk),
                    Resolve,
                    THEM.life(17),
                ]),
        ];
}
