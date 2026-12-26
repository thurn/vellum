// Generated from the card store by `just card header`: notes go below the end marker.
//! Exquisite Archangel {5}{W}{W}
//! Creature — Angel, 5/5
//!
//! Flying
//! If you would lose the game, instead exile this creature and your life total becomes equal to
//! your starting life total.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::ExquisiteArchangel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::LosingGame(you()),
        rewrite: Rewrite::ExileSourceAndSetLife(&Amount::StartingLife(you())),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANGEL: &str = Card::ExquisiteArchangel;
    const BOLT: &str = Card::LightningBolt;
    const FORTUNE: &str = Card::FinalFortune;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("only the chosen Angel replaces the loss on the opponent's turn")
            .interaction(&[BOLT])
            .life(P1, 2)
            .battlefield(P1, &[ANGEL, ANGEL])
            .battlefield(P0, &[ANGEL, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(ANGEL),
                THEM.life(20),
                THEM.controls(ANGEL, 1),
                THEM.has(Zone::Exile, ANGEL, 1),
                ME.controls(ANGEL, 1),
            ]),
        Scenario::new("an instruction to lose the game reduces a higher life total")
            .at(1, P0, TurnStep::PostcombatMain)
            .interaction(&[FORTUNE])
            .life(P0, 30)
            .battlefield(P0, &[ANGEL, ANGEL, Card::Mountain, Card::Mountain])
            .hand(P0, &[FORTUNE])
            .actions(&[
                ME.casts(FORTUNE),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::End),
                Resolve,
                ME.picks(ANGEL),
                ME.controls(ANGEL, 1),
                ME.has(Zone::Exile, ANGEL, 1),
                ME.life(20),
            ]),
        Scenario::new("the player can add one before doubling the life gained after exile")
            .interaction(&[BOLT, Card::AngelOfVitality, Card::TheWindCrystal])
            .life(P1, 3)
            .battlefield(
                P1,
                &[ANGEL, ANGEL, Card::TheWindCrystal, Card::AngelOfVitality],
            )
            .battlefield(P0, &[Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(ANGEL),
                THEM.picks(Card::AngelOfVitality),
                THEM.life(42),
                THEM.controls(ANGEL, 1),
                THEM.has(Zone::Exile, ANGEL, 1),
            ]),
        Scenario::new("a failed draw does not cause another loss at the next check")
            .interaction(&[Card::AncestralRecall])
            .life(P0, 12)
            .battlefield(P0, &[ANGEL, Card::Island])
            .hand(P0, &[Card::AncestralRecall])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(Card::AncestralRecall),
                ME.targets_player(ME),
                Resolve,
                ME.life(20),
                ME.has(Zone::Exile, ANGEL, 1),
                ME.has_cards(Zone::Library, 0),
                advance_to(1, TurnStep::End),
                ME.life(20),
            ]),
        Scenario::new("regeneration prevents a competing move to the graveyard")
            .interaction(&[Card::Inferno])
            .life(P1, 5)
            .battlefield(P1, &[ANGEL])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::DeathWard, Card::Inferno])
            .actions(&[
                ME.casts(Card::DeathWard),
                Resolve,
                ME.has(Zone::Graveyard, Card::DeathWard, 1),
                ME.casts(Card::Inferno),
                Resolve,
                THEM.life(20),
                THEM.has(Zone::Exile, ANGEL, 1),
            ]),
    ];
}
