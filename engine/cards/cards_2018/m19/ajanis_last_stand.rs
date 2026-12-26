// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani's Last Stand {2}{W}{W}
//! Enchantment
//!
//! Whenever a creature or planeswalker you control dies, you may sacrifice this enchantment. If you
//! do, create a 4/4 white Avatar creature token with flying.
//! When a spell or ability an opponent controls causes you to discard this card, if you control a
//! Plains, create a 4/4 white Avatar creature token with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AVATAR: CardDef = Token::AvatarToken.keywords(Keywords::FLYING).card();

/// "Whenever a creature or planeswalker you control dies".
const YOURS_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Whose(&Players::You),
        ]),
    ])),
);

pub static CARD: CardDef = Printed::AjanisLastStand
    .abilities(&[
        Ability::triggered(&YOURS_DIES).effect(&sequence(&[
            // Only if it is still yours: an opponent may have taken it in response
            // (CR 701.21a).
            may(
                you(),
                &sacrifice(Objects::Matching(
                    &Objects::This,
                    Filter::Whose(&Players::You),
                )),
            ),
            if_then(Condition::Did, &create_tokens(you(), &AVATAR, 1)),
        ])),
        Ability::triggered(&Trigger::DISCARDED_BY_OPPONENT)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &AVATAR, 1)),
    ])
    .card()
    .creating(&[&AVATAR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STAND: &str = Card::AjanisLastStand;
    const AVATAR: &str = "Avatar Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an opponent's Mind Rot gives an Avatar to a player with a Plains")
            .interaction(&[Card::MindRot])
            .hand(P0, &[STAND, Card::Island])
            .battlefield(P0, &[Card::Plains])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[Card::MindRot])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::MindRot),
                THEM.targets_player(ME),
                Resolve,
                ME.picks(STAND),
                stack(1),
                Resolve,
                ME.controls(AVATAR, 1),
            ]),
        Scenario::new("without a Plains the discard triggers nothing")
            .interaction(&[Card::MindRot])
            .hand(P0, &[STAND, Card::Island])
            .battlefield(P0, &[Card::Island])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[Card::MindRot])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::MindRot),
                THEM.targets_player(ME),
                Resolve,
                ME.picks(STAND),
                stack(0),
                ME.controls(AVATAR, 0),
            ]),
        Scenario::new("your own spell that has you discard it triggers nothing")
            .interaction(&[Card::MindRot])
            .hand(P0, &[STAND, Card::MindRot])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Plains])
            .actions(&[
                ME.casts(Card::MindRot),
                ME.targets_player(ME),
                Resolve,
                stack(0),
                ME.controls(AVATAR, 0),
            ]),
        Scenario::new("discarding it in the cleanup step triggers nothing")
            .hand(
                P0,
                &[
                    STAND,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P0, &[Card::Plains])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::End),
                ME.passes(),
                ME.picks(STAND),
                stack(0),
                ME.has(Zone::Graveyard, STAND, 1),
                ME.controls(AVATAR, 0),
            ]),
        Scenario::new("a Plains lost in response leaves the trigger doing nothing")
            .interaction(&[Card::MindRot, Card::StripMine])
            .hand(P0, &[STAND, Card::Island])
            .battlefield(P0, &[Card::Plains])
            .battlefield(
                P1,
                &[Card::Swamp, Card::Swamp, Card::Swamp, Card::StripMine],
            )
            .hand(P1, &[Card::MindRot])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::MindRot),
                THEM.targets_player(ME),
                Resolve,
                ME.picks(STAND),
                stack(1),
                THEM.activates(Card::StripMine, 1),
                THEM.targets(Card::Plains),
                Resolve,
                Resolve,
                ME.controls(AVATAR, 0),
            ]),
        Scenario::new("two creatures dying at once give one Avatar")
            .interaction(&[Card::WrathOfGod])
            .battlefield(
                P0,
                &[
                    STAND,
                    Card::GrizzlyBears,
                    Card::GrizzlyBears,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            // An opponent's creature dies too, and triggers nothing.
            .battlefield(P1, &[Card::GrizzlyBears])
            .hand(P0, &[Card::WrathOfGod])
            .actions(&[
                ME.casts(Card::WrathOfGod),
                Resolve,
                Resolve,
                ME.yes(),
                stack(1),
                // The second trigger finds no enchantment to sacrifice.
                Resolve,
                // It still asks, and yes gets nothing.
                ME.yes(),
                ME.controls(AVATAR, 1),
                ME.has(Zone::Graveyard, STAND, 1),
                stack(0),
            ]),
        Scenario::new("an opponent's instant on your turn has you discard it")
            .interaction(&[Card::FuneralCharm])
            .hand(P0, &[STAND])
            .battlefield(P0, &[Card::Plains])
            .battlefield(P1, &[Card::Swamp])
            .hand(P1, &[Card::FuneralCharm])
            .actions(&[
                THEM.casts(Card::FuneralCharm),
                THEM.targets_player(ME),
                Resolve,
                ME.controls(AVATAR, 1),
            ]),
        Scenario::new("discarding it to pay for your own spell triggers nothing")
            .interaction(&[Card::ThrillOfPossibility])
            .hand(P0, &[STAND, Card::ThrillOfPossibility])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Plains])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::ThrillOfPossibility),
                stack(1),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, STAND, 1),
                ME.controls(AVATAR, 0),
            ]),
        Scenario::new("your planeswalker dying lets you sacrifice it for an Avatar")
            .interaction(&[Card::JaceBeleren, Card::LightningBolt])
            .battlefield(P0, &[STAND, Card::JaceBeleren, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Card::JaceBeleren),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(AVATAR, 1),
                ME.has(Zone::Graveyard, STAND, 1),
            ]),
    ];
}
