// Generated from the card store by `just card header`: notes go below the end marker.
//! Sol Ring {1}
//! Artifact
//!
//! {T}: Add {C}{C}.
// End of the generated card header.
// Provisional (unread 8b31acdb2006, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolRing
    .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RING: &str = Card::SolRing;
    const LOTUS: &str = Card::GildedLotus;
    const WRATH: &str = Card::WrathOfGod;

    pub const SCENARIOS: &[Scenario] = &[
        // {2}{W}{W} from three white mana and two colorless leaves one mana floating. The
        // colorless mana pays the generic part, so the one left is white.
        Scenario::new("Sol Ring pays generic mana before the Lotus's colored mana")
            .battlefield(P0, &[RING, LOTUS])
            .hand(P0, &[WRATH])
            .interaction(&[LOTUS, WRATH])
            .actions(&[
                ME.casts(WRATH),
                ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                Action::assert(Assertion::ManaPool {
                    player: P0,
                    amounts: [1, 0, 0, 0, 0, 0],
                }),
            ]),
    ];
}
