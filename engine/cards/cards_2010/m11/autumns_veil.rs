// Generated from the card store by `just card header`: notes go below the end marker.
//! Autumn's Veil {G}
//! Instant
//!
//! Spells you control can't be countered by blue or black spells this turn, and creatures you
//! control can't be the targets of blue or black spells this turn.
// End of the generated card header.

use crate::prelude::*;

const BLUE_OR_BLACK: Filter = Filter::Colors(Colors::BLUE.union(Colors::BLACK));

pub static CARD: CardDef = Printed::AutumnsVeil
    .abilities(&[Ability::spell().effect(&sequence(&[
        change_rule(
            &RuleChange {
                players: you(),
                what: Governed::CounterBy {
                    objects: Objects::All {
                        zone: Zone::Stack,
                        filter: Filter::Any,
                    },
                    by: BLUE_OR_BLACK,
                },
                when: When::Never,
            },
            Duration::EndOfTurn,
        ),
        change_rule(
            &RuleChange {
                players: you(),
                what: Governed::CantBeTargetedBySpells {
                    objects: permanents(creature_you_control()),
                    spells: BLUE_OR_BLACK,
                },
                when: When::Never,
            },
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VEIL: &str = Card::AutumnsVeil;
    const BEAR: &str = Prop::GreenCreature;
    const APPRENTICE: &str = Card::DaringApprentice;
    const TITHE: &str = Card::ManaTithe;
    const SORCERER: &str = Card::ProdigalSorcerer;
    const BLADE: &str = Card::DoomBlade;
    const BOLT: &str = Card::LightningBolt;
    const LANDS: Scenario =
        Scenario::new("").battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest]);

    pub const SCENARIOS: &[Scenario] = &[
        LANDS
            .titled("Autumn's Veil stops a blue spell countering your spell")
            .hand(P0, &[VEIL, BEAR])
            .battlefield(P1, &[Card::Island; 2])
            .hand(P1, &[Prop::Instant])
            .actions(&[
                ME.casts(VEIL),
                Resolve,
                ME.casts(BEAR),
                THEM.casts(Prop::Instant),
                Resolve,
                ME.controls(BEAR, 1),
            ]),
        Scenario::new("Autumn's Veil still lets you counter an opponent's spell")
            .hand(P0, &[VEIL, Prop::Instant])
            .battlefield(P0, &[Card::Forest, Card::Island, Card::Island])
            .hand(P1, &[Prop::FlashCreature])
            .battlefield(P1, &[Card::Swamp; 3])
            .actions(&[
                ME.casts(VEIL),
                Resolve,
                ME.passes(),
                THEM.casts(Prop::FlashCreature),
                ME.casts(Prop::Instant),
                THEM.has(Zone::Graveyard, Prop::FlashCreature, 1),
            ]),
        LANDS
            .titled("Autumn's Veil lets a white spell counter your spell")
            .interaction(&[TITHE])
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[VEIL, BEAR])
            .battlefield(P1, &[Card::Plains])
            .hand(P1, &[TITHE])
            .actions(&[
                ME.casts(VEIL),
                Resolve,
                ME.casts(BEAR),
                THEM.casts(TITHE),
                ME.has(Zone::Graveyard, BEAR, 1),
            ]),
        LANDS
            .titled("Autumn's Veil lets an ability from a blue source counter your spell")
            .interaction(&[APPRENTICE])
            .hand(P0, &[VEIL, BEAR])
            .battlefield(P1, &[APPRENTICE])
            .actions(&[
                ME.casts(VEIL),
                Resolve,
                ME.casts(BEAR),
                THEM.activates(APPRENTICE, 0),
                ME.has(Zone::Graveyard, BEAR, 1),
            ]),
        LANDS
            .titled("A blue spell already aimed at your creature finds it illegal")
            .hand(P0, &[VEIL])
            .battlefield(P0, &[Card::Forest, BEAR])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.passes(),
                THEM.casts(Prop::Removal),
                ME.casts(VEIL),
                Resolve,
                Resolve,
                ME.controls(BEAR, 1),
            ]),
        LANDS
            .titled("Your own black spell can't target your creature after Autumn's Veil")
            .interaction(&[BLADE])
            .hand(P0, &[VEIL, BLADE])
            .battlefield(P0, &[Card::Forest, Card::Swamp, Card::Swamp, BEAR])
            .actions(&[
                ME.casts(VEIL),
                Resolve,
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: BLADE,
                    available: false,
                }),
            ]),
        LANDS
            .titled("A blue source's ability still targets your creature after Autumn's Veil")
            .interaction(&[SORCERER])
            .hand(P0, &[VEIL])
            .battlefield(P0, &[Card::Forest, Prop::Vanilla])
            .battlefield(P1, &[SORCERER])
            .actions(&[
                ME.casts(VEIL),
                Resolve,
                ME.passes(),
                THEM.activates(SORCERER, 0),
                THEM.targets(Prop::Vanilla),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        LANDS
            .titled("A red spell still targets your creature after Autumn's Veil")
            .interaction(&[BOLT])
            .hand(P0, &[VEIL])
            .battlefield(P0, &[Card::Forest, BEAR])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.casts(VEIL),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets(BEAR),
                ME.has(Zone::Graveyard, BEAR, 1),
            ]),
        LANDS
            .titled("Autumn's Veil ends with the turn")
            .hand(P0, &[VEIL])
            .battlefield(P0, &[Card::Forest, BEAR])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(VEIL),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::Removal),
                ME.has(Zone::Hand, BEAR, 1),
            ]),
        Scenario::new("Autumn's Veil keeps a creature spell from being countered by Counterspell")
            .interaction(&[Card::ElvishMystic])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .hand(P0, &[Card::AutumnsVeil, Card::ElvishMystic])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Card::Counterspell])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::AutumnsVeil),
                Action::pass(P1),
                Action::cast(P0, Card::ElvishMystic),
                Action::cast(P1, Card::Counterspell),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::ElvishMystic,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::Counterspell),
                    count: 1,
                }),
            ]),
    ];
}
