// Generated from the card store by `just card header`: notes go below the end marker.
//! Break Down {2}{G}
//! Instant
//!
//! Destroy target artifact or enchantment. Create a Junk token. (It's an artifact with "{T},
//! Sacrifice this token: Exile the top card of your library. You may play that card this turn.
//! Activate only as a sorcery.")
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::JUNK;

pub static CARD: CardDef = Printed::BreakDown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::ARTIFACT.union(Types::ENCHANTMENT),
        )))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(you(), &JUNK, 1),
        ]))])
    .card()
    .creating(&[&JUNK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::JUNK_TOKEN;

    const BREAK_DOWN: &str = Card::BreakDown;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Break Down's Junk exiles the top card, which may be played this turn")
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .battlefield(P1, &[Prop::Artifact])
            .hand(P0, &[BREAK_DOWN])
            .library(P0, &[Card::Plains, Card::Island])
            .actions(&[
                ME.casts(BREAK_DOWN),
                Resolve,
                THEM.controls(Prop::Artifact, 0),
                ME.controls(JUNK_TOKEN, 1),
                ME.activates(JUNK_TOKEN, 0),
                Resolve,
                ME.controls(JUNK_TOKEN, 0),
                ME.has(Zone::Exile, Card::Plains, 1),
                ME.plays(Card::Plains),
                ME.controls(Card::Plains, 1),
                ME.has(Zone::Library, Card::Island, 1),
            ]),
        Scenario::new("An artifact creature regenerates from Break Down")
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .battlefield(P1, &[Card::Plains, Prop::ColorlessCreature])
            .hand(P0, &[BREAK_DOWN])
            .hand(P1, &[Prop::Regeneration])
            .actions(&[
                ME.casts(BREAK_DOWN),
                THEM.casts(Prop::Regeneration),
                Resolve,
                THEM.controls(Prop::ColorlessCreature, 1),
                THEM.tapped(Prop::ColorlessCreature, 1),
                ME.controls(JUNK_TOKEN, 1),
            ]),
        Scenario::new("Break Down makes no Junk when its only target leaves")
            .battlefield(
                P0,
                &[Card::Forest, Card::Forest, Card::Forest, Prop::Equipment],
            )
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[BREAK_DOWN])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(BREAK_DOWN),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Equipment),
                Resolve,
                ME.has(Zone::Hand, Prop::Equipment, 1),
                ME.has(Zone::Graveyard, BREAK_DOWN, 1),
                ME.controls(JUNK_TOKEN, 0),
            ]),
        Scenario::new("A Junk is activated only as a sorcery")
            .permanents(P0, &[Permanent::token(JUNK_TOKEN)])
            .battlefield(P0, &[Card::Plains, Prop::Vanilla])
            .hand(P0, &[Prop::Regeneration, BREAK_DOWN])
            .library(P0, &[Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
        Scenario::new("A tapped Junk cannot be activated")
            .permanents(P0, &[Permanent::token(JUNK_TOKEN).tapped()])
            .battlefield(P0, &[Card::Forest])
            .hand(P0, &[Card::Forest, BREAK_DOWN])
            .library(P0, &[Card::Plains])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    ];
}
