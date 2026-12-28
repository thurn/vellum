// Generated from the card store by `just card header`: notes go below the end marker.
//! Kai Winn, Faithless Leader {1}{B}
//! Legendary Creature — Bajoran Cleric, 3/1
//!
//! As Kai Winn enters, choose a nonland card name.
//! Whenever an opponent casts a spell with the chosen name or activates an ability of a source with
//! the chosen name, that player loses 3 life.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Or activates an ability of a source with the chosen name": a mana ability is one too, and a
/// card in a hand or a graveyard is a source.
const ACTIVATES: Trigger = Trigger::activates_ability_of_the_named(Players::EachOpponent);

pub static CARD: CardDef = Printed::KaiWinnFaithlessLeader
    .abilities(&[
        Ability::replacing(&Replacement::choose_name_as_enters_among(&nonland())),
        Ability::triggered(
            &const {
                Trigger::casts(Players::EachOpponent, Filter::Chosen(ChosenKind::CardName))
                    .also(&ACTIVATES)
            },
        )
        .effect(&lose_life(that_player(), 3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::KaiWinnFaithlessLeader;
    const DISCIPLE: &str = Card::DiscipleOfGrace;
    const GUIDE: &str = Card::ElvishSpiritGuide;
    const STONE: &str = Card::MindStone;

    /// P0 casts Kai Winn in the first turn and names a card. Both players have cards to draw.
    const fn kai(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .hand(P0, &[SELF])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        kai("an opponent who casts the named card loses 3 life")
            .interaction(&[DISCIPLE])
            .battlefield(P1, &[Card::Plains, Card::Plains])
            .hand(P1, &[DISCIPLE])
            .actions(&[
                ME.casts(SELF),
                Resolve,
                ME.names(DISCIPLE),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(DISCIPLE),
                stack(2),
                Resolve,
                THEM.life(17),
            ]),
        kai("an opponent who cycles the named card from their hand loses 3 life")
            .interaction(&[DISCIPLE])
            .battlefield(P1, &[Card::Plains, Card::Plains])
            .hand(P1, &[DISCIPLE])
            .actions(&[
                ME.casts(SELF),
                Resolve,
                ME.names(DISCIPLE),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.activates(DISCIPLE, 0),
                stack(2),
                Resolve,
                THEM.life(17),
            ]),
        kai("an opponent who exiles the named card from their hand for mana loses 3 life")
            .interaction(&[GUIDE, Card::LlanowarElves])
            .hand(P1, &[GUIDE, Card::LlanowarElves])
            .actions(&[
                ME.casts(SELF),
                Resolve,
                ME.names(GUIDE),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::LlanowarElves),
                stack(2),
                Resolve,
                THEM.life(17),
            ]),
        // Its own cost sacrifices the artifact, and the {1} comes from an Island.
        kai("an opponent who sacrifices the named artifact for its ability loses 3 life")
            .interaction(&[STONE])
            .battlefield(P1, &[STONE, Card::Island])
            .actions(&[
                ME.casts(SELF),
                Resolve,
                ME.names(STONE),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.activates(STONE, 1),
                stack(2),
                Resolve,
                THEM.life(17),
            ]),
        kai("its controller and a source with another name cost nobody life")
            .interaction(&[DISCIPLE, STONE])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Plains, Card::Plains])
            .battlefield(P1, &[STONE, Card::Island])
            .hand(P0, &[SELF, DISCIPLE])
            .actions(&[
                ME.casts(SELF),
                Resolve,
                ME.names(DISCIPLE),
                ME.activates(DISCIPLE, 0),
                stack(1),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.activates(STONE, 1),
                stack(1),
                Resolve,
                ME.life(20),
                THEM.life(20),
            ]),
    ];
}
