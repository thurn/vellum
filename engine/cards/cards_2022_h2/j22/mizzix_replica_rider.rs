// Generated from the card store by `just card header`: notes go below the end marker.
//! Mizzix, Replica Rider {4}{R}
//! Legendary Creature — Goblin Wizard, 4/5
//!
//! Flying
//! Whenever you cast a spell from anywhere other than your hand, you may pay {1}{U/R}. If you do,
//! copy that spell and you may choose new targets for the copy. If the copy is a permanent spell,
//! it gains haste and "At the beginning of your end step, sacrifice this permanent." (A copy of a
//! permanent spell becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If the copy is a permanent spell, it gains ..." is an instruction that follows the copying, not
/// an exception of the copy, so a later copy of the token has neither ability. The token keeps what
/// its spell gained on the stack.
pub static CARD: CardDef = Printed::MizzixReplicaRider
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts_outside_hand(Players::You, Filter::Any)).effect(
            &sequence(&[
                may_pay(you(), mana("{1}{U/R}")),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        copy_spell(Objects::TriggeredOn),
                        if_then(
                            Condition::Is(those(), Filter::Types(Types::PERMANENT)),
                            &modify(
                                those(),
                                &[
                                    Modification::AddKeywords(Keywords::HASTE),
                                    Modification::Grant(GrantIx::new(0)),
                                ],
                                Duration::Indefinite,
                            ),
                        ),
                    ]),
                ),
            ]),
        ),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MIZZIX: &str = Card::MizzixReplicaRider;
    /// A 2/1 to cast from a graveyard while its owner controls a Zombie.
    const CRAWLER: &str = Card::Gravecrawler;
    const ZOMBIE: &str = Card::WalkingCorpse;

    pub const SCENARIOS: &[Scenario] = &[
        // What the copy gained on the stack stays with the token it becomes. The card itself gains
        // nothing: it can't attack, and it is still there after the end step.
        Scenario::new("the token of a copied creature spell has haste and is sacrificed")
            .interaction(&[CRAWLER, ZOMBIE])
            .battlefield(
                P0,
                &[MIZZIX, ZOMBIE, Card::Swamp, Card::Mountain, Card::Mountain],
            )
            .graveyard(P0, &[CRAWLER])
            .actions(&[
                ME.casts(CRAWLER),
                Resolve,
                ME.yes(),
                Resolve,
                ME.controls(CRAWLER, 1),
                Resolve,
                ME.controls(CRAWLER, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CRAWLER),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(CRAWLER, 1),
            ]),
    ];
}
