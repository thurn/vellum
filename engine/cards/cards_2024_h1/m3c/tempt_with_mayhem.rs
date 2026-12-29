// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempt with Mayhem {1}{R}{R}
//! Instant
//!
//! Tempting offer — Choose target instant or sorcery spell. Each opponent may copy that spell and
//! may choose new targets for the copy they control. You copy that spell once plus an additional
//! time for each opponent who copied the spell this way. You may choose new targets for the copies
//! you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemptWithMayhem
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
        .effect(&sequence(&[
            offer_each(
                each_opponent(),
                &copy_spell_for(that_player(), target()),
                &copy_spell(target()),
            ),
            copy_spell(target()),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Tempting offer")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TEMPT: &str = Card::TemptWithMayhem;
    const BOLT: &str = Card::LightningBolt;
    const MOUNTAIN: &str = Card::Mountain;
    const THIRD: Player = Player(P2);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("One opponent of two accepts, and the caster copies twice")
            .seats(3)
            .battlefield(P0, &[MOUNTAIN; 4])
            .hand(P0, &[BOLT, TEMPT])
            .interaction(&[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.casts(TEMPT),
                Resolve,
                THEM.yes(),
                THIRD.no(),
                THEM.targets_player(ME),
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                stack(4),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                THEM.life(11),
                ME.life(17),
                THIRD.life(20),
            ]),
        Scenario::new("Both opponents decline, and the caster still copies once")
            .seats(3)
            .battlefield(P0, &[MOUNTAIN; 4])
            .hand(P0, &[BOLT, TEMPT])
            .interaction(&[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.casts(TEMPT),
                Resolve,
                THEM.no(),
                THIRD.no(),
                ME.targets_player(THIRD),
                stack(2),
                Resolve,
                Resolve,
                THEM.life(17),
                THIRD.life(17),
            ]),
        Scenario::new("The copy of a spell whose target is gone takes a new one")
            .seats(3)
            .battlefield(P0, &[MOUNTAIN; 5])
            .battlefield(P1, &[Card::GrizzlyBears])
            .hand(P0, &[BOLT, BOLT, TEMPT])
            .interaction(&[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(Card::GrizzlyBears),
                ME.casts(BOLT),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                ME.casts(TEMPT),
                Resolve,
                THEM.no(),
                THIRD.no(),
                ME.targets_player(THEM),
                stack(2),
                Resolve,
                THEM.life(17),
            ]),
    ];
}
