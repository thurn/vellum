// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhox {4}{G}{G}
//! Creature — Rhino Beast, 5/5
//!
//! You may have this creature assign its combat damage as though it weren't blocked.
//! {2}{G}: Regenerate this creature. (The next time this creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rhox
    .abilities(&[
        Ability::rule_change(&assigns_combat_damage(
            Objects::This,
            Assigns::AsThoughUnblocked,
        )),
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&regenerate(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RHOX: &str = Card::Rhox;
    const MOTHER: &str = Card::MotherOfRunes;

    /// Rhox attacks into Grizzly Bears, which blocks it.
    const fn blocked(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[RHOX])
            .battlefield(P1, &[Prop::GreenCreature])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Its controller says no: the damage goes to the blocker as usual, all 5 of it.
        blocked("Rhox that says no deals its damage to its blocker").actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RHOX),
            THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
            ME.no(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
            THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
        ]),
        // Rhox's ruling: the player may be dealt the damage even if the blocker has protection
        // from green, which would prevent damage dealt to the blocker.
        Scenario::new("Rhox deals its damage to the player past a protected blocker")
            .interaction(&[MOTHER])
            .battlefield(P0, &[RHOX])
            .battlefield(P1, &[MOTHER, Prop::GreenCreature])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(RHOX),
                THEM.activates(MOTHER, 0),
                THEM.targets(Prop::GreenCreature),
                Resolve,
                THEM.chooses_color(Colors::GREEN),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                ME.yes(),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(15),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
        // "{2}{G}: Regenerate this creature.": the shield replaces Get Lost's destruction and
        // removes Rhox from combat (CR 701.19a), so it deals no combat damage.
        Scenario::new("Rhox regenerates from a destroy effect")
            .interaction(&[Card::GetLost])
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest, RHOX])
            .battlefield(P1, &[Card::Plains, Card::Plains])
            .hand(P1, &[Card::GetLost])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.activates(RHOX, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(RHOX),
                THEM.casts(Card::GetLost),
                ME.controls(RHOX, 1),
                ME.attacking(RHOX, 0),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
    ];
}
