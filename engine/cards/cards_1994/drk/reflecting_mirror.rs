// Generated from the card store by `just card header`: notes go below the end marker.
//! Reflecting Mirror {4}
//! Artifact
//!
//! {X}, {T}: Change the target of target spell with a single target if that target is you. The new
//! target must be a player. X is twice the mana value of that spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target spell with a single target if that target is you."
const AIMED_AT_YOU: &TargetSpec = &TargetSpec::one(
    TargetKind::Spell,
    Filter::Targets {
        what: &Recipients::Players(Players::You),
        only: true,
    },
)
.with_a_single_target();

pub static CARD: CardDef = Printed::ReflectingMirror
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::GenericMana(&Amount::Times(2, &Amount::ManaValue(target()))),
        CostPart::TAP,
    ]))
    .target(AIMED_AT_YOU)
    .effect(&Effect::OnStack(StackEffect::ChangeTargets {
        of: target(),
        how: TargetChange::ChangeTheTargetToPlayer,
    }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MIRROR: &str = Card::ReflectingMirror;
    const ISLAND: &str = Card::Island;
    const MOUNTAIN: &str = Card::Mountain;
    const SPIKE: &str = Card::LavaSpike;

    /// P1's main phase.
    const fn theirs(name: &'static str) -> Scenario {
        Scenario::new(name).at(2, P1, TurnStep::PrecombatMain)
    }

    pub const SCENARIOS: &[Scenario] = &[
        theirs("a spell of mana value 1 is turned on its caster for two mana")
            .interaction(&[SPIKE])
            .battlefield(P0, &[MIRROR, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[MOUNTAIN])
            .hand(P1, &[SPIKE])
            .actions(&[
                THEM.casts(SPIKE),
                THEM.targets_player(ME),
                ME.activates(MIRROR, 0),
                ME.tapped(ISLAND, 2),
                Resolve,
                ME.life(20),
                THEM.life(17),
            ]),
        theirs("one mana can't pay for a spell of mana value 1, so its controller is not asked")
            .interaction(&[SPIKE])
            .battlefield(P0, &[MIRROR, ISLAND])
            .battlefield(P1, &[MOUNTAIN])
            .hand(P1, &[SPIKE])
            .actions(&[
                THEM.casts(SPIKE),
                THEM.targets_player(ME),
                ME.tapped(MIRROR, 0),
                ME.life(17),
            ]),
        // X is 2 on the stack, so the mana value of Blaze is 3 (see CR 202.3e).
        theirs("the X announced for the spell counts in its mana value")
            .interaction(&[Card::Blaze])
            .battlefield(
                P0,
                &[
                    MIRROR, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                ],
            )
            .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P1, &[Card::Blaze])
            .actions(&[
                THEM.casts(Card::Blaze),
                THEM.x(2),
                THEM.targets_player(ME),
                ME.activates(MIRROR, 0),
                ME.tapped(ISLAND, 6),
                Resolve,
                ME.life(20),
                THEM.life(18),
            ]),
        theirs("a spell aimed at another player is no target")
            .interaction(&[SPIKE])
            .battlefield(P0, &[MIRROR, ISLAND, ISLAND])
            .battlefield(P1, &[MOUNTAIN])
            .hand(P1, &[SPIKE])
            .actions(&[
                THEM.casts(SPIKE),
                THEM.targets_player(THEM),
                ME.tapped(MIRROR, 0),
                THEM.life(17),
            ]),
        // Lightning Strike would cost four mana, so Lightning Bolt is the only target offered.
        theirs("only a spell that its controller can pay for is offered")
            .interaction(&[Card::LightningBolt, Card::LightningStrike])
            .battlefield(P0, &[MIRROR, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P1, &[Card::LightningBolt, Card::LightningStrike])
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                THEM.casts(Card::LightningStrike),
                THEM.targets_player(ME),
                ME.activates(MIRROR, 0),
                ME.tapped(ISLAND, 2),
                Resolve,
                Resolve,
                ME.life(17),
                THEM.life(17),
            ]),
        theirs("with several players its controller chooses the new target")
            .seats(3)
            .interaction(&[SPIKE])
            .battlefield(P0, &[MIRROR, ISLAND, ISLAND])
            .battlefield(P1, &[MOUNTAIN])
            .hand(P1, &[SPIKE])
            .actions(&[
                THEM.casts(SPIKE),
                THEM.targets_player(ME),
                ME.activates(MIRROR, 0),
                Resolve,
                ME.targets_player(Player(P2)),
                ME.life(20),
                THEM.life(20),
                Player(P2).life(17),
            ]),
    ];
}
