// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirage Phalanx {4}{R}{R}
//! Creature — Human Soldier, 4/4
//!
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! As long as Mirage Phalanx is paired with another creature, each of those creatures has "At the
//! beginning of combat on your turn, create a token that's a copy of this creature, except it has
//! haste and loses soulbond. Exile it at end of combat."
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MiragePhalanx
    .excepts(&[CopyException(&[
        CopyChange::AddKeywords(Keywords::HASTE),
        CopyChange::WithoutSoulbond,
    ])])
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::grant(0)],
        }),
        // The delayed ability the granted ability creates (ability 3).
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                create_copy_except(you(), Objects::This, ExceptIx::new(0)),
                delay_with(3, those()),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PHALANX: &str = Card::MiragePhalanx;
    const BEAR: &str = Prop::Vanilla;
    const GERALF: &str = Card::StitcherGeralf;
    const CORPSE: &str = Card::WalkingCorpse;
    const ZOMBIE: &str = "Zombie Token";

    pub const SCENARIOS: &[Scenario] = &[
        // Each paired creature gets the combat trigger. The Phalanx's copy has haste and no
        // soulbond, so it offers no new pair, and both tokens are exiled at end of combat.
        Scenario::new("Mirage Phalanx's pair each make a hasty copy without soulbond")
            .hand(P0, &[PHALANX])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    BEAR,
                ],
            )
            .actions(&[
                ME.casts(PHALANX),
                Resolve,
                stack(1),
                Resolve,
                ME.picks_up_to(BEAR),
                Action::order_trigger(P0, PHALANX, 128),
                Resolve,
                Resolve,
                stack(0),
                ME.controls(PHALANX, 2),
                ME.controls(BEAR, 2),
                ME.passes(),
                ME.done_attacking(),
                Action::order_trigger(P0, PHALANX, 3),
                Resolve,
                Resolve,
                ME.controls(PHALANX, 1),
                ME.controls(BEAR, 1),
            ]),
        // The creature has left by the time its trigger resolves: the copy is of what it was.
        Scenario::new("Mirage Phalanx's partner is copied after it has died")
            .interaction(&[Card::Murder])
            .hand(P0, &[PHALANX, Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    BEAR,
                ],
            )
            .actions(&[
                ME.casts(PHALANX),
                Resolve,
                stack(1),
                Resolve,
                ME.picks_up_to(BEAR),
                ME.passes(),
                Action::order_trigger(P0, PHALANX, 128),
                ME.casts(Card::Murder),
                ME.targets(BEAR),
                Resolve,
                stack(2),
                // The now unpaired Phalanx may pair with the token of itself.
                Resolve,
                stack(2),
                Resolve,
                ME.picks_up_to(PHALANX),
                Resolve,
                ME.controls(PHALANX, 2),
                ME.controls(BEAR, 1),
            ]),
        // The X/X token has left by the time its trigger resolves: the copy keeps its X.
        Scenario::new("Mirage Phalanx's X/X token partner is copied with its X after it has died")
            .interaction(&[Card::Murder, Card::StitcherGeralf])
            .hand(P0, &[Card::Murder])
            .battlefield(
                P0,
                &[
                    PHALANX,
                    GERALF,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .library(P0, &[CORPSE, CORPSE, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.activates(GERALF, 0),
                Resolve,
                ME.picks_up_to(CORPSE),
                ME.picks_up_to(CORPSE),
                stack(1),
                Resolve,
                ME.picks_up_to(ZOMBIE),
                ME.passes(),
                Action::order_trigger(P0, PHALANX, 128),
                ME.casts(Card::Murder),
                ME.targets(ZOMBIE),
                Resolve,
                stack(2),
                Resolve,
                stack(2),
                Resolve,
                ME.picks_up_to(ZOMBIE),
                Resolve,
                ME.controls(ZOMBIE, 1),
                ME.token_pt(ZOMBIE, 4, 4),
            ]),
    ];
}
