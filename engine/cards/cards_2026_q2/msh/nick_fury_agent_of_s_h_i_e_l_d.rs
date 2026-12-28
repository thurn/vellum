// Generated from the card store by `just card header`: notes go below the end marker.
//! Nick Fury, Agent of S.H.I.E.L.D. {W}
//! Legendary Creature — Human Spy Hero, 2/1
//!
//! Power-up — {W}{U}{B}{R}{G}: Put two +1/+1 counters on Nick Fury, then look at the top seven
//! cards of your library. You may put a Hero, Equipment, or Vehicle card from among them onto the
//! battlefield. If it's a double-faced card, you may transform it. Put the rest on the bottom of
//! your library in a random order. (Activate each power-up ability only once. Reduce the cost by
//! his mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NickFuryAgentOfSHIELD
    .abilities(&[Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            dig_choose(
                you(),
                7,
                &Choose {
                    count: 1,
                    up_to: true,
                    filter: Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Hero),
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Subtype(Subtype::Vehicle),
                    ]),
                    to: PutTo::BattlefieldMayTransform,
                    different: None,
                },
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FURY: &str = Card::NickFuryAgentOfSHIELD;
    const BANNER: &str = Card::BruceBanner;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Nick Fury's controller may transform the double-faced card he puts onto the battlefield",
    )
    .battlefield(
        P0,
        &[
            FURY,
            Card::Plains,
            Card::Island,
            Card::Swamp,
            Card::Mountain,
            Card::Forest,
        ],
    )
    .library(P0, &[BANNER, Card::Island, Card::Island])
    .interaction(&[BANNER])
    .actions(&[
        ME.activates(FURY, 0),
        Resolve,
        ME.yes(),
        ME.yes(),
        ME.controls("The Incredible Hulk", 1),
    ])];
}
