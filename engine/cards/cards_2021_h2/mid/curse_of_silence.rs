// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Silence {W}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! As this Aura enters, choose a card name.
//! Spells with the chosen name enchanted player casts cost {2} more to cast.
//! Whenever enchanted player casts a spell with the chosen name, you may sacrifice this Aura. If
//! you do, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfSilence
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardName)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::Enchanted,
            Filter::Chosen(ChosenKind::CardName),
            SpellCost::More(2),
        )),
        Ability::triggered(&Trigger::casts(
            Players::Enchanted,
            Filter::Chosen(ChosenKind::CardName),
        ))
        .effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfSilence;
    const FIREBOLT: &str = Card::Firebolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Curse of Silence taxes the enchanted player's named spell and is sacrificed",
        )
        .interaction(&[FIREBOLT])
        .battlefield(P0, &[Card::Plains])
        .battlefield(P1, &[Card::Mountain; 4])
        .hand(P0, &[CURSE])
        .hand(P1, &[FIREBOLT])
        .library(P0, &[Card::Forest])
        .actions(&[
            ME.casts(CURSE),
            ME.targets_player(THEM),
            Resolve,
            ME.names(FIREBOLT),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(FIREBOLT),
            THEM.targets_player(ME),
            THEM.tapped(Card::Mountain, 3),
            stack(2),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, CURSE, 1),
            ME.has(Zone::Hand, Card::Forest, 1),
        ]),
        Scenario::new("Curse of Silence leaves its controller's named spell alone")
            .interaction(&[FIREBOLT])
            .battlefield(P0, &[Card::Plains, Card::Mountain])
            .hand(P0, &[CURSE, FIREBOLT])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                ME.names(FIREBOLT),
                ME.casts(FIREBOLT),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                THEM.life(18),
                ME.controls(CURSE, 1),
            ]),
    ];
}
