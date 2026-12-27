// Generated from the card store by `just card header`: notes go below the end marker.
//! Twining Twins {2}{U}{U}
//! Creature — Faerie Wizard, 4/4
//!
//! Flying, vigilance, ward {1}
//!
//! Swift Spiral {1}{W}
//! Instant — Adventure
//!
//! Exile target nontoken creature. Return it to the battlefield under its owner's control at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TwiningTwins,
    PrintedShape::TwiningTwins,
    &[
        Printed::TwiningTwins
            .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
            .abilities(&[Ability::ward(Cost::mana(mana("{1}")))]),
        Printed::SwiftSpiral.abilities(&[
            Ability::spell()
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
                ))
                .effect(&sequence(&[exile(target()), delay_with(1, those())])),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .effect(&return_to_battlefield(carried_object())),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// The cast for Gemrazer's mutate cost, its first option.
    const MUTATE: Action = Action::Cast {
        player: P0,
        card: Card::Gemrazer,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };
    const LANDS: &[&str] = &[
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // A card on top of a token makes a nontoken creature (see CR 731.2d). The card returns,
        // and the token under it is gone.
        Scenario::new("Swift Spiral exiles and returns a card mutated over a token")
            .interaction(&[Card::Gemrazer, Card::RaiseTheAlarm])
            .battlefield(P0, LANDS)
            .hand(
                P0,
                &[Card::TwiningTwins, Card::Gemrazer, Card::RaiseTheAlarm],
            )
            .actions(&[
                ME.casts(Card::RaiseTheAlarm),
                Resolve,
                MUTATE,
                Resolve,
                ME.yes(),
                ME.casts_face(Card::TwiningTwins, FaceIx::BACK),
                Resolve,
                ME.controls(Card::Gemrazer, 0),
                ME.has(Zone::Exile, Card::Gemrazer, 1),
                ME.controls("Soldier Token", 1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(Card::Gemrazer, 1),
                ME.has(Zone::Exile, Card::Gemrazer, 0),
                ME.controls("Soldier Token", 1),
            ]),
        // With the token on top the creature is a token (see CR 731.2d), so Swift Spiral has
        // no target. The second Raise the Alarm is a spell the two lands left can pay for, which
        // gives the player priority.
        Scenario::new("Swift Spiral cannot target a token with a card mutated under it")
            .interaction(&[Card::Gemrazer, Card::RaiseTheAlarm])
            .battlefield(P0, LANDS)
            .hand(
                P0,
                &[
                    Card::TwiningTwins,
                    Card::Gemrazer,
                    Card::RaiseTheAlarm,
                    Card::RaiseTheAlarm,
                ],
            )
            .actions(&[
                ME.casts(Card::RaiseTheAlarm),
                Resolve,
                MUTATE,
                Resolve,
                ME.no(),
                ME.controls("Soldier Token", 2),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: Card::TwiningTwins,
                    available: false,
                }),
            ]),
    ];
}
