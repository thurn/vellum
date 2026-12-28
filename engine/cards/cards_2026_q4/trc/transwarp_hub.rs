// Generated from the card store by `just card header`: notes go below the end marker.
//! Transwarp Hub {2}{U}
//! Artifact — Spacecraft
//!
//! When this Spacecraft enters, mill five cards. You may put up to two artifact cards from among
//! them into your hand.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery.)
//! 3+ | {T}: Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranswarpHub
    .abilities(&[
        when_enters(&sequence(&[
            mill(you(), 5),
            Effect::ChooseCards {
                player: you(),
                among: Objects::Matching(&those(), Filter::Types(Types::ARTIFACT)),
                count: Amount::Fixed(2),
                limit: vellum_card::PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Look).places(Place::Hand, Place::None),
            },
            return_to_hand(those()),
        ])),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<3>(&[Modification::grant(0)])),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HUB: &str = Card::TranswarpHub;
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two of the milled artifacts go to hand")
            .hand(P0, &[HUB])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
            .library(
                P0,
                &[
                    Prop::Artifact,
                    Prop::Equipment,
                    Prop::Vanilla,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(HUB),
                Resolve,
                Resolve,
                ME.picks_up_to(Prop::Artifact),
                ME.picks_up_to(Prop::Equipment),
                ME.has(Zone::Hand, Prop::Artifact, 1),
                ME.has(Zone::Hand, Prop::Equipment, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Card::Island, 2),
            ]),
        Scenario::new("At three charge counters a creature can't be blocked")
            .permanents(P0, &[Permanent::new(HUB).counters(CounterKind::Charge, 3)])
            .battlefield(P0, &[Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.activates_granted(HUB, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
