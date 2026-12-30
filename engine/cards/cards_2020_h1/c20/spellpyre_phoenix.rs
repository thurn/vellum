// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellpyre Phoenix {3}{R}{R}
//! Creature — Phoenix, 4/2
//!
//! Flying
//! When this creature enters, you may return target instant or sorcery card with a cycling ability
//! from your graveyard to your hand.
//! At the beginning of each end step, if you cycled two or more cards this turn, return this card
//! from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellpyrePhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    instant_or_sorcery(),
                    Filter::HasCycling,
                    Filter::Owned(&Players::You),
                ]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .in_graveyard()
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CardsCycled, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PHOENIX: &str = Card::SpellpyrePhoenix;
    const TACTICS: &str = Card::IntimidationTactics;
    /// "Cycling—Pay 2 life", on a card with no trigger on cycling, so only the Phoenix has the game
    /// count the cards cycled.
    const WRAITH: &str = Card::StreetWraith;
    const CRYPT: &str = Card::TormodsCrypt;
    const PLAINS: &str = Card::Plains;
    const MOUNTAIN: &str = Card::Mountain;

    const ENTERS: Scenario = Scenario::setup()
        .interaction(&[TACTICS, WRAITH])
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[PHOENIX])
        .graveyard(P0, &[Prop::Sorcery, WRAITH, TACTICS]);
    const BURIED: Scenario = Scenario::setup()
        .interaction(&[WRAITH])
        .graveyard(P0, &[PHOENIX])
        .hand(P0, &[WRAITH, WRAITH])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6]);

    pub const SCENARIOS: &[Scenario] = &[
        ENTERS
            .titled("Spellpyre Phoenix returns a sorcery card with cycling")
            .actions(&[
                ME.casts(PHOENIX),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, TACTICS, 1),
                ME.has_cards(Zone::Graveyard, 2),
            ]),
        ENTERS
            .titled("Spellpyre Phoenix may leave the card in the graveyard")
            .actions(&[
                ME.casts(PHOENIX),
                Resolve,
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, TACTICS, 1),
            ]),
        Scenario::new("Spellpyre Phoenix returns no card of an opponent")
            .interaction(&[TACTICS])
            .battlefield(P0, &[MOUNTAIN; 5])
            .hand(P0, &[PHOENIX])
            .graveyard(P1, &[TACTICS])
            .actions(&[ME.casts(PHOENIX), Resolve, stack(0)]),
        BURIED
            .titled("Two cards cycled return Spellpyre Phoenix in your end step")
            .actions(&[
                ME.activates(WRAITH, 0),
                Resolve,
                ME.activates(WRAITH, 0),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Hand, PHOENIX, 1),
                // Keep the replay going past the end step for the player who cycled.
                advance_to(2, TurnStep::PrecombatMain),
            ]),
        BURIED
            .titled("One card cycled leaves Spellpyre Phoenix in the graveyard")
            .actions(&[
                ME.activates(WRAITH, 0),
                Resolve,
                advance_to(1, TurnStep::End),
                stack(0),
                ME.has(Zone::Graveyard, PHOENIX, 1),
            ]),
        BURIED
            .titled("Two cards cycled in an opponent's turn return Spellpyre Phoenix")
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                ME.activates(WRAITH, 0),
                Resolve,
                THEM.passes(),
                // Nobody can respond, so it resolves at once.
                ME.activates(WRAITH, 0),
                advance_to(2, TurnStep::End),
                Resolve,
                ME.has(Zone::Hand, PHOENIX, 1),
            ]),
        Scenario::new("Cards an opponent cycled do not return Spellpyre Phoenix")
            .interaction(&[WRAITH])
            .at(2, P1, TurnStep::PrecombatMain)
            .graveyard(P0, &[PHOENIX])
            .hand(P1, &[WRAITH, WRAITH])
            .library(P1, &[PLAINS; 6])
            .actions(&[
                THEM.activates(WRAITH, 0),
                Resolve,
                THEM.activates(WRAITH, 0),
                Resolve,
                advance_to(2, TurnStep::End),
                stack(0),
                ME.has(Zone::Graveyard, PHOENIX, 1),
            ]),
        BURIED
            .titled("Spellpyre Phoenix exiled in response does not return")
            .interaction(&[WRAITH, CRYPT])
            .battlefield(P1, &[CRYPT])
            .actions(&[
                ME.activates(WRAITH, 0),
                Resolve,
                ME.activates(WRAITH, 0),
                Resolve,
                advance_to(1, TurnStep::End),
                ME.passes(),
                THEM.activates(CRYPT, 0),
                THEM.targets_player(ME),
                Resolve,
                // Nobody can respond any more, so the ability resolves and finds nothing.
                stack(0),
                ME.has(Zone::Exile, PHOENIX, 1),
                ME.has(Zone::Hand, PHOENIX, 0),
            ]),
    ];
}
