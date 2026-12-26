// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Leeches {2}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! As this permanent transforms into Curse of Leeches, attach it to a player.
//! At the beginning of enchanted player's upkeep, they lose 1 life and you gain 1 life.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Leeching Lurker
//! Creature — Leech Horror, 4/4
//!
//! Lifelink
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CurseOfLeeches,
    PrintedShape::CurseOfLeeches,
    &[
        Printed::CurseOfLeeches.abilities(&[
            Ability::spell().target(&TargetSpec::player()),
            Ability::replacing(&Replacement::this_transforms(Rewrite::AttachToChosenPlayer)),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Enchanted)).effect(
                &sequence(&[lose_life(that_player(), 1), gain_life(you(), 1)]),
            ),
            Ability::daybound(),
        ]),
        Printed::LeechingLurker
            .keywords(Keywords::LIFELINK)
            .abilities(&[Ability::nightbound()]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfLeeches;

    pub const SCENARIOS: &[Scenario] = &[
        // The controller of the Lurker chooses whom to curse as day returns, before that
        // player's upkeep.
        Scenario::new("Day turns Leeching Lurker back into a Curse on a chosen player")
            .night()
            .permanents(P0, &[Permanent::new(CURSE).transformed()])
            .hand(P0, &[Prop::ColorlessCreature, Prop::ColorlessCreature])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(Prop::ColorlessCreature),
                Resolve,
                ME.casts(Prop::ColorlessCreature),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                ME.passes(),
                ME.chooses_player(THEM),
                it_is(TimeOfDay::Day),
                stack(1),
                Resolve,
                THEM.life(19),
                ME.life(21),
            ]),
    ];
}
