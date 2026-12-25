// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortified Beachhead
//! Land
//!
//! As this land enters, you may reveal a Soldier card from your hand. This land enters tapped
//! unless you revealed a Soldier card this way or you control a Soldier.
//! {T}: Add {W} or {U}.
//! {5}, {T}: Soldiers you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SOLDIER: Filter = Filter::Subtype(Subtype::Soldier);

pub static CARD: CardDef = Printed::FortifiedBeachhead
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal_or_control(
            &SOLDIER,
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::All(&[SOLDIER, Filter::Whose(&Players::You)])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEACHHEAD: &str = Card::FortifiedBeachhead;
    /// A Human Soldier.
    const SOLDIER: &str = Card::EliteVanguard;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("revealing a Soldier card has it enter untapped")
            .hand(P0, &[BEACHHEAD, SOLDIER])
            .actions(&[
                ME.plays(BEACHHEAD),
                ME.picks_up_to(SOLDIER),
                ME.tapped(BEACHHEAD, 0),
                ME.has(Zone::Hand, SOLDIER, 1),
            ]),
        Scenario::new("a player who declines to reveal has it enter tapped")
            .hand(P0, &[BEACHHEAD, SOLDIER])
            .actions(&[
                ME.plays(BEACHHEAD),
                ME.done_picking(),
                ME.tapped(BEACHHEAD, 1),
            ]),
        Scenario::new("with no Soldier to show or control it enters tapped")
            .hand(P0, &[BEACHHEAD])
            .actions(&[ME.plays(BEACHHEAD), ME.tapped(BEACHHEAD, 1)]),
        // No question is asked of a player who already controls a Soldier.
        Scenario::new("a Soldier on the battlefield has it enter untapped, and pumps")
            .battlefield(
                P0,
                &[
                    SOLDIER,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[BEACHHEAD])
            .actions(&[
                ME.plays(BEACHHEAD),
                ME.tapped(BEACHHEAD, 0),
                ME.activates(BEACHHEAD, 2),
                Resolve,
                ME.pt(SOLDIER, 3, 2),
            ]),
    ];
}
