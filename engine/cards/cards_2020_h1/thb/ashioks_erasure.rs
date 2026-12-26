// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashiok's Erasure {2}{U}{U}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, exile target spell.
//! Your opponents can't cast spells with the same name as the exiled card.
//! When this enchantment leaves the battlefield, return the exiled card to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshioksErasure
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::spell())
            .effect(&exile_linked(target())),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastNamed(Named::ExiledWithThis),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_hand(exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ERASURE: &str = Card::AshioksErasure;
    const DISENCHANT: &str = Card::Disenchant;

    const GIANT: &str = Card::BonecrusherGiant;

    /// The opponent's main phase, with the mana to exile a spell they cast.
    const EXILES: Scenario = Scenario::setup()
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::Island; 4])
        .hand(P0, &[ERASURE]);

    const fn castable(card: &'static str, available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P1,
            zone: Zone::Hand,
            card,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The land in hand keeps the main phase open.
        EXILES
            .titled("Ashiok's Erasure stops the opponent casting another copy of the exiled spell")
            .battlefield(P1, &[Card::Island; 5])
            .hand(
                P1,
                &[
                    Prop::Vanilla,
                    Prop::Vanilla,
                    Prop::UntargetedSpell,
                    Card::Island,
                ],
            )
            .actions(&[
                THEM.casts(Prop::Vanilla),
                ME.casts(ERASURE),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                castable(Prop::Vanilla, false),
                castable(Prop::UntargetedSpell, true),
            ]),
        // In exile the card has only the name of its creature, so its Adventure can be cast.
        EXILES
            .titled("Ashiok's Erasure that exiled Bonecrusher Giant still lets Stomp be cast")
            .interaction(&[GIANT])
            .battlefield(P1, &[Card::Mountain; 6])
            .hand(P1, &[GIANT, GIANT, Card::Mountain])
            .actions(&[
                THEM.casts(GIANT),
                THEM.passes(),
                ME.casts(ERASURE),
                Resolve,
                Resolve,
                THEM.has(Zone::Exile, GIANT, 1),
                // To pass, to play the Mountain or to cast Stomp.
                THEM.deciding(DecisionKind::Priority, 3),
                THEM.casts_face(GIANT, FaceIx::BACK),
                THEM.targets_player(ME),
                Resolve,
                ME.life(18),
            ]),
        // The card goes back to its owner's hand, and nothing is exiled any longer.
        EXILES
            .titled("The exiled card returns and can be cast once Ashiok's Erasure is destroyed")
            .interaction(&[DISENCHANT])
            .battlefield(
                P1,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P1, &[Prop::Vanilla, DISENCHANT, Card::Island])
            .actions(&[
                THEM.casts(Prop::Vanilla),
                ME.casts(ERASURE),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                THEM.casts(DISENCHANT),
                Resolve,
                Resolve,
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
                castable(Prop::Vanilla, true),
            ]),
    ];
}
