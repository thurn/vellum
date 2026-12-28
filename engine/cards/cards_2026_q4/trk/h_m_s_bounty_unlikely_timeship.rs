// Generated from the card store by `just card header`: notes go below the end marker.
//! H.M.S. Bounty, Unlikely Timeship {4}{U}
//! Legendary Artifact — Spacecraft, 3/4
//!
//! When H.M.S. Bounty enters, you may search your library for a Whale card, reveal it, put it into
//! your hand, then shuffle.
//! Station
//! 8+ | Flying
//! Whenever H.M.S. Bounty deals combat damage to a player, draw a card. If you control a Whale and
//! haven't begun an extra turn this game, take an extra turn after this one.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROL_A_WHALE: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Whale),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::HMSBountyUnlikelyTimeship
    .abilities(&[
        when_enters(&may(
            you(),
            &search(you(), Filter::Subtype(Subtype::Whale), Found::RevealToHand),
        )),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::grant(0),
        ])),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            draw(you(), 1),
            if_then(
                Condition::All(&[
                    CONTROL_A_WHALE,
                    Condition::Not(&Condition::BegunExtraTurnThisGame(Players::You)),
                ]),
                &extra_turn(you()),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOUNTY: &str = Card::HMSBountyUnlikelyTimeship;
    const WHALE: &str = Card::KillerWhale;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("H.M.S. Bounty with a Whale gives one extra turn a game")
                .interaction(&[WHALE])
                .permanents(
                    P0,
                    &[
                        Permanent::new(BOUNTY).counters(CounterKind::Charge, 8),
                        Permanent::new(WHALE),
                    ],
                )
                .library(P0, &[Card::Island; 6])
                .library(P1, &[Card::Island; 6])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(BOUNTY),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(17),
                    ME.has_cards(Zone::Hand, 1),
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.has_cards(Zone::Hand, 0),
                    ME.passes(),
                    ME.attacks_with(BOUNTY),
                    ME.done_attacking(),
                    advance_to(2, TurnStep::PostcombatMain),
                    THEM.life(14),
                    ME.has_cards(Zone::Hand, 3),
                    advance_to(3, TurnStep::PrecombatMain),
                    THEM.has_cards(Zone::Hand, 1),
                ]),
        ];
}
