// Generated from the card store by `just card header`: notes go below the end marker.
//! Piracy {U}{U}
//! Sorcery
//!
//! Until end of turn, you may tap lands you don't control for mana. Spend this mana only to cast
//! spells.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TAP_THEIR_LANDS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TapOthersLandsForMana,
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::Piracy
    .abilities(&[Ability::spell().effect(&change_rule(&TAP_THEIR_LANDS, Duration::EndOfTurn))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PIRACY: &str = Card::Piracy;
    const ROD: &str = Card::RodOfRuin;
    const BEARS: &str = Prop::GreenCreature;

    const fn bears_castable(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: BEARS,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The opponent's lands pay only once they are tapped by hand, and their mana can cast
        // the Bears but not pay for Rod of Ruin's ability.
        Scenario::new("Piracy's mana from an opponent's lands casts spells only")
            .interaction(&[ROD])
            .battlefield(P0, &[Card::Island, Card::Island, ROD])
            .hand(P0, &[PIRACY, BEARS])
            .battlefield(P1, &[Card::Forest, Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(PIRACY),
                Resolve,
                bears_castable(false),
                ME.activates(Card::Forest, 0),
                ME.activates(Card::Forest, 0),
                ME.activates(Card::Forest, 0),
                THEM.tapped(Card::Forest, 3),
                ME.mana(ManaColor::Green, 3),
                ME.can_activate(ROD, false),
                bears_castable(true),
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                ME.mana(ManaColor::Green, 1),
            ]),
        Scenario::new("Piracy leaves mana from your own lands unrestricted")
            .interaction(&[ROD])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    ROD,
                ],
            )
            .hand(P0, &[PIRACY])
            .actions(&[
                ME.casts(PIRACY),
                Resolve,
                ME.activates(Card::Forest, 0),
                ME.activates(Card::Forest, 0),
                ME.activates(Card::Forest, 0),
                ME.activates(ROD, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
            ]),
    ];
}
