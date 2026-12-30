// Generated from the card store by `just card header`: notes go below the end marker.
//! Robaran Mercenaries {3}{W}
//! Creature — Human Mercenary, 3/4
//!
//! Vigilance
//! This creature has all activated abilities of all legendary creatures you control.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "All legendary creatures you control".
static LENT: Lent = Lent {
    from: LentFrom::Battlefield(Filter::All(&[
        Filter::Supertypes(Supertypes::LEGENDARY),
        Filter::Types(Types::CREATURE),
        yours(),
    ])),
    which: Lends::Activated,
};

pub static CARD: CardDef = Printed::RobaranMercenaries
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::Lend(&LENT)],
    })])
    .wordings(&[Wording::of(0).says_each()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MERCENARIES: &str = Card::RobaranMercenaries;
    const ARCANIS: &str = Card::ArcanisTheOmnipotent;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Robaran Mercenaries draws three with Arcanis's ability")
            .interaction(&[ARCANIS])
            .battlefield(P0, &[MERCENARIES, ARCANIS])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.activates_lent(MERCENARIES, 0, 0),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
                ME.tapped(MERCENARIES, 1),
                ME.tapped(ARCANIS, 0),
            ]),
        Scenario::new("Robaran Mercenaries has the ability of a stolen legendary creature")
            .interaction(&[ARCANIS, Card::ActOfTreason])
            .battlefield(
                P0,
                &[MERCENARIES, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .battlefield(P1, &[ARCANIS])
            .hand(P0, &[Card::ActOfTreason])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                ME.targets(ARCANIS),
                Resolve,
                ME.activates_lent(MERCENARIES, 0, 0),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
            ]),
        Scenario::new("an opponent's legendary creature lends Robaran Mercenaries nothing")
            .interaction(&[ARCANIS])
            .battlefield(P0, &[MERCENARIES])
            .battlefield(P1, &[ARCANIS])
            .hand(P0, &[Card::Island])
            .actions(&[ME.can_activate(MERCENARIES, false)]),
    ];
}
