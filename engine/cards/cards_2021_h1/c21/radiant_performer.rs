// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Performer {3}{R}{R}
//! Creature — Human Wizard, 2/2
//!
//! Flash
//! When this creature enters, if you cast it from your hand, choose target spell or ability that
//! targets only a single permanent or player. Copy that spell or ability for each other permanent
//! or player the spell or ability could target. Each copy targets a different one of those
//! permanents and players.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A single permanent or player" (see CR 115.9c).
const PERMANENT_OR_PLAYER: Recipients = Recipients::Both(each_player(), permanents(Filter::Any));

pub static CARD: CardDef = Printed::RadiantPerformer
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
        .target(&TargetSpec::one(
            TargetKind::SpellOrAbility,
            Filter::Targets {
                what: &PERMANENT_OR_PLAYER,
                only: true,
            },
        ))
        .effect(&Effect::OnStack(StackEffect::CopyForEachPermanentOrPlayer(
            target(),
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PERFORMER: &str = Card::RadiantPerformer;
    const SORCERER: &str = Card::ProdigalSorcerer;

    // The ping at the opponent is copied for its controller, the Performer and the Sorcerer.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Radiant Performer copies an ability for everything else it could target",
            )
            .interaction(&[SORCERER])
            .battlefield(
                P0,
                &[
                    SORCERER,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[PERFORMER])
            .actions(&[
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                ME.casts(PERFORMER),
                Resolve,
                Resolve,
                ME.picks(PERFORMER),
                ME.picks(SORCERER),
                stack(4),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                ME.life(19),
                THEM.life(19),
                ME.controls(SORCERER, 0),
            ]),
        ];
}
