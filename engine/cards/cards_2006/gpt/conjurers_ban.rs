// Generated from the card store by `just card header`: notes go below the end marker.
//! Conjurer's Ban {W}{B}
//! Sorcery
//!
//! Choose a card name. Until your next turn, spells with the chosen name can't be cast and lands
//! with the chosen name can't be played.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConjurersBan
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CardName),
        change_rule(
            &RuleChange {
                players: Players::EachPlayer,
                what: Governed::CastNamed(Named::SpellChosen),
                when: When::Never,
            },
            Duration::UntilYourNextTurn,
        ),
        change_rule(
            &RuleChange {
                players: Players::EachPlayer,
                what: Governed::PlayLandsNamed(Named::SpellChosen),
                when: When::Never,
            },
            Duration::UntilYourNextTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BAN: &str = Card::ConjurersBan;
    const BOLT: &str = Card::LightningBolt;
    const FARSEEK: &str = Card::Farseek;
    const PATHWAY: &str = Card::BrightclimbPathway;

    pub const SCENARIOS: &[Scenario] = &[
        // Each player may still play an Island, and pass.
        Scenario::new("no player can play a land with the name until its caster's next turn")
            .battlefield(P0, &[Card::Plains, Card::Swamp])
            .hand(P0, &[BAN, Card::Mountain, Card::Island])
            .library(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P1, &[Card::Mountain, Card::Island])
            .library(P1, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .actions(&[
                ME.casts(BAN),
                Resolve,
                ME.names(Card::Mountain),
                ME.has(Zone::Hand, Card::Mountain, 2),
                ME.deciding(DecisionKind::Priority, 2),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.deciding(DecisionKind::Priority, 2),
                advance_to(3, TurnStep::PrecombatMain),
                ME.plays(Card::Mountain),
                ME.controls(Card::Mountain, 1),
            ]),
        Scenario::new("no player can cast a spell with the name until its caster's next turn")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Plains, Card::Swamp, Card::Mountain])
            .hand(P0, &[BAN, BOLT])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(BAN),
                Resolve,
                ME.names(BOLT),
                ME.deciding(DecisionKind::Priority, 2),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.deciding(DecisionKind::Priority, 2),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        // An effect that puts a land onto the battlefield doesn't play it (see CR 305.4).
        Scenario::new("an effect may put a land with the name onto the battlefield")
            .interaction(&[FARSEEK])
            .battlefield(P0, &[Card::Plains, Card::Swamp, Card::Forest, Card::Forest])
            .hand(P0, &[BAN, FARSEEK])
            .library(P0, &[Card::Island, Card::Mountain, Prop::Vanilla])
            .actions(&[
                ME.casts(BAN),
                Resolve,
                ME.names(Card::Mountain),
                ME.casts(FARSEEK),
                Resolve,
                ME.picks_up_to(Card::Mountain),
                ME.controls(Card::Mountain, 1),
            ]),
        // The name is that of the face being played, so the other face of the card stays playable.
        Scenario::new("a card with two land faces is played with the face that has another name")
            .interaction(&[PATHWAY])
            .battlefield(P0, &[Card::Plains, Card::Swamp])
            .hand(P0, &[BAN, PATHWAY])
            .library(P0, &[Prop::Vanilla, Prop::Vanilla])
            .actions(&[
                ME.casts(BAN),
                Resolve,
                ME.names(PATHWAY),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
    ];
}
