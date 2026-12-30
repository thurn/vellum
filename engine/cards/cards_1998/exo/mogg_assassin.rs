// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg Assassin {2}{R}
//! Creature — Goblin Assassin, 2/1
//!
//! {T}: You choose target creature an opponent controls, and that opponent chooses target creature.
//! Flip a coin. If you win the flip, destroy the creature you chose. If you lose the flip, destroy
//! the creature your opponent chose.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoggAssassin
    .abilities(&[Ability::activated(Cost::TAP)
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
            TargetSpec::chosen_by_controller_of_first(),
        ])
        .effect(&sequence(&[
            flip_coin(you()),
            if_else(
                if_you_win_the_flip(),
                &destroy(target()),
                &destroy(nth_target(1)),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASSASSIN: &str = Card::MoggAssassin;
    const ELK: &str = Prop::Vanilla;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Winning the flip destroys the creature you chose")
            .seed(0)
            .battlefield(P0, &[ASSASSIN, BEARS])
            .battlefield(P1, &[ELK, Prop::Flier])
            .actions(&[
                ME.activates(ASSASSIN, 0),
                ME.targets(ELK),
                THEM.targets(BEARS),
                Resolve,
                THEM.has(Zone::Graveyard, ELK, 1),
                ME.controls(BEARS, 1),
            ]),
        Scenario::new("Losing the flip destroys the creature your opponent chose")
            .seed(4)
            .battlefield(P0, &[ASSASSIN, BEARS])
            .battlefield(P1, &[ELK, Prop::Flier])
            .actions(&[
                ME.activates(ASSASSIN, 0),
                ME.targets(ELK),
                THEM.targets(BEARS),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
                THEM.controls(ELK, 1),
            ]),
        Scenario::new("The opponent can choose the creature you chose")
            .battlefield(P0, &[ASSASSIN])
            .battlefield(P1, &[ELK, Prop::Flier])
            .actions(&[
                ME.activates(ASSASSIN, 0),
                ME.targets(ELK),
                THEM.targets(ELK),
                Resolve,
                THEM.has(Zone::Graveyard, ELK, 1),
                ME.controls(ASSASSIN, 1),
            ]),
        Scenario::new("The other player's Assassin lets you choose the second creature")
            .at(2, P1, TurnStep::PrecombatMain)
            .seed(0)
            .battlefield(P0, &[ELK, BEARS])
            .battlefield(P1, &[ASSASSIN])
            .actions(&[
                THEM.activates(ASSASSIN, 0),
                THEM.targets(ELK),
                ME.targets(ASSASSIN),
                Resolve,
            ]),
        Scenario::new("The controller of the first target chooses among three players")
            .seats(3)
            .seed(4)
            .battlefield(P0, &[ASSASSIN])
            .battlefield(P1, &[ELK, Prop::Flier])
            .battlefield(P2, &[BEARS])
            .actions(&[
                ME.activates(ASSASSIN, 0),
                ME.targets(BEARS),
                Player(P2).targets(ELK),
                Resolve,
                THEM.has(Zone::Graveyard, ELK, 1),
                Player(P2).controls(BEARS, 1),
            ]),
        // The ability is its controller's, so the opponent may choose the hexproof Gladecover
        // Scout across the table and not their own Slippery Bogle.
        Scenario::new("The opponent cannot choose their own hexproof creature")
            .seed(0)
            .interaction(&[Card::SlipperyBogle, Card::GladecoverScout])
            .battlefield(P0, &[ASSASSIN, Card::GladecoverScout])
            .battlefield(P1, &[ELK, Card::SlipperyBogle])
            .actions(&[
                ME.activates(ASSASSIN, 0),
                THEM.targets(Card::GladecoverScout),
                Resolve,
                THEM.has(Zone::Graveyard, ELK, 1),
                ME.controls(Card::GladecoverScout, 1),
                THEM.controls(Card::SlipperyBogle, 1),
            ]),
        Scenario::new("The flip still happens once the creature you chose has left")
            .seed(4)
            .interaction(&[Card::Unsummon])
            .battlefield(P0, &[ASSASSIN, BEARS])
            .battlefield(P1, &[ELK, Card::Island])
            .hand(P1, &[Card::Unsummon])
            .actions(&[
                ME.activates(ASSASSIN, 0),
                THEM.targets(BEARS),
                THEM.casts(Card::Unsummon),
                THEM.targets(ELK),
                stack(0),
                THEM.has(Zone::Hand, ELK, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];
}
