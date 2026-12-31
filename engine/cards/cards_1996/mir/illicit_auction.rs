// Generated from the card store by `just card header`: notes go below the end marker.
//! Illicit Auction {3}{R}{R}
//! Sorcery
//!
//! Each player may bid life for control of target creature. You start the bidding with a bid of 0.
//! In turn order, each player may top the high bid. The bidding ends if the high bid stands. The
//! high bidder loses life equal to the high bid and gains control of the creature. (This effect
//! lasts indefinitely.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllicitAuction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::BidLifeBetween {
                bidders: Players::EachPlayer,
                opening: 0,
            }),
            Effect::LoseLife {
                player: Players::Chosen,
                amount: Amount::ThatMany,
            },
            modify(
                target(),
                &[Modification::ControlBy(&Players::Chosen)],
                Duration::Indefinite,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AUCTION: &str = Card::IllicitAuction;
    const LANDS: &[&str] = &[Card::Mountain; 5];

    pub const SCENARIOS: &[Scenario] = &[
        // The opening bid of 0 stands, and costs no life.
        Scenario::new("Illicit Auction goes to its caster when nobody tops 0")
            .battlefield(P0, LANDS)
            .hand(P0, &[AUCTION])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(AUCTION),
                Resolve,
                THEM.chooses_number(0),
                ME.controls(Prop::Vanilla, 1),
                ME.life(20),
                THEM.life(20),
            ]),
        // A bid may exceed the bidder's life, because the life is lost and not paid.
        Scenario::new("Illicit Auction takes a bid above the bidder's life total")
            .battlefield(P0, LANDS)
            .hand(P0, &[AUCTION])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(AUCTION),
                Resolve,
                THEM.chooses_number(2),
                ME.chooses_number(25),
                THEM.chooses_number(0),
                ME.life(-5),
                THEM.life(20),
            ]),
        // The third player passes, and bids again once the high bid is topped.
        Scenario::new("Illicit Auction goes round three players until the high bid stands")
            .seats(3)
            .battlefield(P0, LANDS)
            .hand(P0, &[AUCTION])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(AUCTION),
                Resolve,
                Player(P1).chooses_number(1),
                Player(P2).chooses_number(0),
                ME.chooses_number(2),
                Player(P1).chooses_number(0),
                Player(P2).chooses_number(3),
                ME.chooses_number(0),
                Player(P1).chooses_number(0),
                Player(P2).controls(Prop::Vanilla, 1),
            ]),
    ];
}
