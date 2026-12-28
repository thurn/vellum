// Generated from the card store by `just card header`: notes go below the end marker.
//! Outrider en-Kor {2}{W}
//! Creature — Kor Rebel Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! {0}: The next 1 damage that would be dealt to this creature this turn is dealt to target
//! creature you control instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OutriderEnKor
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::flanking(),
        Ability::activated(Cost::mana(mana("{0}")))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&redirect_next_from_this(1, target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Two activations send 2 of the damage to another creature")
                .interaction(&[Card::LightningBolt])
                .battlefield(P0, &[Card::OutriderEnKor, Prop::GreenWhiteCreature])
                .battlefield(P1, &[Card::Mountain])
                .hand(P1, &[Card::LightningBolt])
                .actions(&[
                    ME.activates(Card::OutriderEnKor, 1),
                    ME.targets(Prop::GreenWhiteCreature),
                    Resolve,
                    ME.activates(Card::OutriderEnKor, 1),
                    ME.targets(Prop::GreenWhiteCreature),
                    Resolve,
                    ME.passes(),
                    THEM.casts(Card::LightningBolt),
                    THEM.targets(Card::OutriderEnKor),
                    Resolve,
                    ME.controls(Card::OutriderEnKor, 1),
                    ME.controls(Prop::GreenWhiteCreature, 1),
                ]),
        ];
}
