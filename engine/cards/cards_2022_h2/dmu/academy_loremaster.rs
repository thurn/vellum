// Generated from the card store by `just card header`: notes go below the end marker.
//! Academy Loremaster {U}{U}
//! Creature — Human Wizard, 2/3
//!
//! At the beginning of each player's draw step, that player may draw an additional card. If they
//! do, spells they cast this turn cost {2} more to cast.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spells they cast this turn cost {2} more to cast."
static TAX: RuleChange =
    RuleChange::spell_costs(Players::ThatPlayer, Filter::Any, SpellCost::More(2));

pub static CARD: CardDef = Printed::AcademyLoremaster
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer)).effect(&sequence(
            &[
                may(that_player(), &draw(that_player(), 1)),
                if_then(if_you_do(), &change_rule(&TAX, Duration::EndOfTurn)),
            ],
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LOREMASTER: &str = Card::AcademyLoremaster;

    /// The opponent draws for their turn, and Academy Loremaster's ability asks them.
    const THEIR_DRAW: Scenario = Scenario::setup()
        .permanents(P0, &[Permanent::new(LOREMASTER).tapped()])
        .battlefield(P1, &[Card::Plains; 4])
        .hand(P1, &[Prop::Sorcery])
        .library(P0, &[Card::Island; 3])
        .library(P1, &[Card::Island; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        THEIR_DRAW
            .titled("an opponent who draws an additional card pays {2} more this turn")
            .actions(&[
                advance_to(2, TurnStep::Draw),
                Resolve,
                THEM.yes(),
                THEM.has(Zone::Hand, Card::Island, 2),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::Sorcery),
                THEM.tapped(Card::Plains, 3),
            ]),
        THEIR_DRAW
            .titled("an opponent who declines pays no more")
            .actions(&[
                advance_to(2, TurnStep::Draw),
                Resolve,
                THEM.no(),
                THEM.has(Zone::Hand, Card::Island, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::Sorcery),
                THEM.tapped(Card::Plains, 1),
            ]),
        Scenario::new("only the player who drew pays more")
            .permanents(P0, &[Permanent::new(LOREMASTER).tapped()])
            .battlefield(P0, &[Card::Plains])
            .battlefield(P1, &[Card::Island; 2])
            .hand(P0, &[Prop::Regeneration])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                advance_to(2, TurnStep::Draw),
                Resolve,
                THEM.yes(),
                ME.casts(Prop::Regeneration),
                ME.tapped(Card::Plains, 1),
            ]),
    ];
}
