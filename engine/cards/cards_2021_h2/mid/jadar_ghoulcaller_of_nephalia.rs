// Generated from the card store by `just card header`: notes go below the end marker.
//! Jadar, Ghoulcaller of Nephalia {1}{B}
//! Legendary Creature — Human Wizard, 1/1
//!
//! At the beginning of your end step, if you control no creatures with decayed, create a 2/2 black
//! Zombie creature token with decayed. (It can't block. When it attacks, sacrifice it at end of
//! combat.)
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;

/// Creatures you control with decayed: Jadar's intervening-if counts them.
const DECAYED_CREATURES_YOU_CONTROL: Amount = Amount::Count(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::DECAYED),
        ]),
        Filter::Whose(&Players::You),
    ]),
});

/// "If you control no creatures with decayed": checked both when the trigger would go on the
/// stack and as it resolves (CR 603.4).
static NO_DECAYED_CREATURES: Condition = Condition::Compare(
    DECAYED_CREATURES_YOU_CONTROL,
    Comparison::Equal,
    Amount::Fixed(0),
);

static END_STEP_TRIGGER: Trigger = Trigger::step(TurnStep::End, Players::You);

static CREATE_ZOMBIE: Effect = create_tokens(Players::You, &ZOMBIE_DECAYED, 1);

pub static CARD: CardDef = Printed::JadarGhoulcallerOfNephalia
    .abilities(&[Ability::triggered(&END_STEP_TRIGGER)
        .only_if(&NO_DECAYED_CREATURES)
        .effect(&CREATE_ZOMBIE)])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JADAR: &str = Card::JadarGhoulcallerOfNephalia;
    const ZOMBIE: &str = "Zombie Token";
    const DRESS_DOWN: &str = Card::DressDown;

    pub const SCENARIOS: &[Scenario] = &[
        // At the beginning of your end step with no creatures with decayed, Jadar creates one
        // 2/2 black Zombie creature token with decayed.
        Scenario::new("Jadar creates a decayed Zombie at your end step")
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[JADAR])
            .actions(&[
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.has(Zone::Battlefield, ZOMBIE, 1),
            ]),
        // If you already control a creature with decayed, Jadar's intervening-if doesn't trigger
        // on your next end step.
        Scenario::new("Jadar does not create a second Zombie while you control one with decayed")
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[JADAR])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Battlefield, ZOMBIE, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(3, TurnStep::End),
                stack(0),
                ME.has(Zone::Battlefield, ZOMBIE, 1),
            ]),
        // The decayed Zombie token can't block (CR 702.147a).
        Scenario::new("Decayed Zombie token cannot block")
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[JADAR])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Battlefield, ZOMBIE, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                // Jadar can block, so the blocker decision offers Jadar and Done (2 options),
                // never the decayed Zombie.
                ME.deciding(DecisionKind::Blocker, 2),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(18),
            ]),
        // When the decayed Zombie attacks, its attack trigger schedules a delayed sacrifice at
        // end of combat (CR 702.147a).
        Scenario::new("Decayed Zombie attacks, deals damage, and is sacrificed at end of combat")
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[JADAR])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Battlefield, ZOMBIE, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ZOMBIE),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                stack(1),
                Resolve,
                advance_to(3, TurnStep::EndOfCombat),
                THEM.life(18),
                stack(1),
                Resolve,
                ME.has(Zone::Battlefield, ZOMBIE, 0),
            ]),
        // Once the decayed Zombie attacks, its delayed sacrifice fires at end of combat even
        // if Dress Down removes all its abilities before end of combat.
        Scenario::new("Decayed Zombie that loses decayed after attacking is still sacrificed")
            .interaction(&[DRESS_DOWN])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[JADAR, Card::Island, Card::Island])
            .hand(P0, &[DRESS_DOWN])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Battlefield, ZOMBIE, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ZOMBIE),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                Resolve,
                ME.casts(DRESS_DOWN),
                Resolve,
                // Dress Down's enter trigger draws a card.
                Resolve,
                advance_to(3, TurnStep::EndOfCombat),
                THEM.life(18),
                stack(1),
                Resolve,
                ME.has(Zone::Battlefield, ZOMBIE, 0),
            ]),
    ];
}
