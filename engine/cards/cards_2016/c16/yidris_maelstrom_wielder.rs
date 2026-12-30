// Generated from the card store by `just card header`: notes go below the end marker.
//! Yidris, Maelstrom Wielder {U}{B}{R}{G}
//! Legendary Creature — Ogre Wizard, 5/4
//!
//! Trample
//! Whenever Yidris deals combat damage to a player, as you cast spells from your hand this turn,
//! they gain cascade. (When you cast the spell, exile cards from the top of your library until you
//! exile a nonland card that costs less. You may cast it without paying its mana cost. Put the
//! exiled cards on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "As you cast spells from your hand this turn, they gain cascade."
static CASCADE_FROM_HAND: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GrantCastAbility {
        spells: Filter::InZone(Zone::Hand),
        grant: GrantIx::new(0),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::YidrisMaelstromWielder
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&change_rule(&CASCADE_FROM_HAND, Duration::EndOfTurn)),
    ])
    .grants(&[Ability::cascade()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const YIDRIS: &str = Card::YidrisMaelstromWielder;
    const LIONS: &str = Card::SavannahLions;
    const OGRE: &str = Card::GrayOgre;
    const MOUNTAIN: &str = Card::Mountain;

    const SETUP: Scenario = Scenario::setup()
        .battlefield(P0, &[YIDRIS, MOUNTAIN, MOUNTAIN, MOUNTAIN, Card::Plains])
        .hand(P0, &[OGRE])
        .library(P0, &[LIONS, MOUNTAIN]);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("After Yidris connects, a spell cast from hand cascades")
            .interaction(&[LIONS, OGRE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(YIDRIS),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                THEM.life(15),
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(OGRE),
                stack(2),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, LIONS),
                Resolve,
                Resolve,
                ME.controls(LIONS, 1),
                ME.controls(OGRE, 1),
            ]),
        SETUP
            .titled("A copy of Yidris's trigger gives a second instance of cascade")
            .interaction(&[Card::StrionicResonator, LIONS, OGRE])
            .library(P0, &[LIONS, LIONS, MOUNTAIN])
            .battlefield(
                P0,
                &[
                    YIDRIS,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    Card::Plains,
                    Card::StrionicResonator,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(YIDRIS),
                advance_to(1, TurnStep::CombatDamage),
                ME.activates(Card::StrionicResonator, 0),
                Resolve,
                Resolve,
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(OGRE),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, LIONS),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, LIONS),
                Resolve,
                Resolve,
                ME.controls(LIONS, 2),
                ME.controls(OGRE, 1),
            ]),
        SETUP
            .titled("Before Yidris deals damage, a spell has no cascade")
            .interaction(&[OGRE])
            .actions(&[ME.casts(OGRE), stack(1), Resolve, ME.controls(OGRE, 1)]),
        SETUP
            .titled("Cascade from Yidris ends with the turn")
            .interaction(&[LIONS, OGRE])
            .library(P0, &[MOUNTAIN, LIONS, MOUNTAIN])
            .library(P1, &[MOUNTAIN, MOUNTAIN])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(YIDRIS),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(OGRE),
                ME.controls(OGRE, 1),
                ME.controls(LIONS, 0),
                ME.has(Zone::Exile, LIONS, 0),
            ]),
    ];
}
