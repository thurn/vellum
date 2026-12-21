// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellrune Painter {2}{R}
//! Creature — Human Shaman Werewolf, 2/3
//!
//! Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Spellrune Howler
//! Creature — Werewolf, 3/4
//!
//! Whenever you cast an instant or sorcery spell, this creature gets +2/+2 until end of turn.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SpellrunePainter,
    PrintedShape::SpellrunePainter,
    &[
        Printed::SpellrunePainter.abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            ),
            Ability::daybound(),
        ]),
        Printed::SpellruneHowler.abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
            ),
            Ability::nightbound(),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PAINTER: &str = Card::SpellrunePainter;
    const HOWLER: &str = "Spellrune Howler";
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("It transforms after a turn with no spells and returns after two spells")
                .at(1, P0, TurnStep::End)
                .day()
                .battlefield(P0, &[PAINTER])
                .battlefield(P1, &[Card::Mountain, Card::Mountain])
                .hand(P1, &[BOLT, BOLT])
                .interaction(&[BOLT])
                .actions(&[
                    advance_to(2, TurnStep::Upkeep),
                    it_is(TimeOfDay::Night),
                    ME.controls(HOWLER, 1),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(BOLT),
                    THEM.targets_player(ME),
                    Resolve,
                    THEM.casts(BOLT),
                    THEM.targets_player(ME),
                    Resolve,
                    advance_to(3, TurnStep::Upkeep),
                    it_is(TimeOfDay::Day),
                    ME.controls(PAINTER, 1),
                ]),
        ];
}
