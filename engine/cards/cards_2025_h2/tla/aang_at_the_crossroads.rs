// Generated from the card store by `just card header`: notes go below the end marker.
//! Aang, at the Crossroads {2}{G}{W}{U}
//! Legendary Creature — Human Avatar Ally, 3/3
//!
//! Flying
//! When Aang enters, look at the top five cards of your library. You may put a creature card with
//! mana value 4 or less from among them onto the battlefield. Put the rest on the bottom of your
//! library in a random order.
//! When another creature you control leaves the battlefield, transform Aang at the beginning of the
//! next upkeep.
//!
//! Aang, Destined Savior
//! Legendary Creature — Avatar Ally, 4/4
//!
//! Flying
//! Land creatures you control have vigilance.
//! At the beginning of combat on your turn, earthbend 2. (Target land you control becomes a 0/0
//! creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is
//! exiled, return it to the battlefield tapped.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AangAtTheCrossroads,
    PrintedShape::AangAtTheCrossroads,
    &[
        Printed::AangAtTheCrossroads
            .keywords(Keywords::FLYING)
            .abilities(&[
                when_enters(&dig_choose(
                    you(),
                    5,
                    &Choose {
                        count: 1,
                        up_to: true,
                        filter: Filter::All(&[creature(), mana_value_at_most(4)]),
                        to: PutTo::Battlefield { tapped: false },
                        different: None,
                    },
                    LibraryRest::Bottom(LibraryOrder::Random),
                )),
                Ability::triggered(&Trigger::of(
                    TriggerEvent::Leaves,
                    vellum_card::Subject::Another(creature_you_control()),
                ))
                .effect(&delay(2)),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer).next())
                    .effect(&transform(this())),
            ]),
        Printed::AangDestinedSavior
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        creature(),
                        yours(),
                    ])),
                    condition: None,
                    modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
                }),
                Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
                    .target(&earthbend_target())
                    .effect(&earthbend(target(), Amount::Fixed(2))),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AANG: &str = Card::AangAtTheCrossroads;
    const SAVIOR: &str = "Aang, Destined Savior";
    const UNSUMMON: &str = Card::Unsummon;

    pub const SCENARIOS: &[Scenario] = &[
        // Each creature that left made a delayed trigger. The second finds that Aang has
        // transformed since it was created, so it does nothing (CR 701.27g).
        Scenario::new("two creatures that left in one turn transform Aang only once")
            .interaction(&[UNSUMMON])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(
                P0,
                &[AANG, Prop::Vanilla, Prop::Flier, Card::Island, Card::Island],
            )
            .hand(P0, &[UNSUMMON, UNSUMMON])
            .library(P0, &[Card::Plains; 3])
            .library(P1, &[Card::Plains; 3])
            .actions(&[
                ME.casts(UNSUMMON),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.casts(UNSUMMON),
                ME.targets(Prop::Flier),
                Resolve,
                Resolve,
                ME.controls(AANG, 1),
                advance_to(2, TurnStep::Upkeep),
                stack(2),
                Resolve,
                ME.controls(SAVIOR, 1),
                Resolve,
                ME.controls(SAVIOR, 1),
            ]),
        // The upkeep in which the creature left has begun, so the next one is a turn later.
        Scenario::new("a creature that leaves during an upkeep transforms Aang at the next one")
            .interaction(&[UNSUMMON])
            .at(2, P1, TurnStep::Upkeep)
            .battlefield(P0, &[AANG, Prop::Vanilla])
            .library(P0, &[Card::Plains; 3])
            .battlefield(P1, &[Card::Island])
            .hand(P1, &[UNSUMMON])
            .library(P1, &[Card::Plains; 3])
            .actions(&[
                THEM.casts(UNSUMMON),
                THEM.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(AANG, 1),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.controls(SAVIOR, 1),
            ]),
        // The second delayed trigger is created before Aang transforms and resolves a turn
        // later, when he has transformed since.
        Scenario::new("a creature that leaves in response doesn't turn Aang back a turn later")
            .interaction(&[UNSUMMON])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[AANG, Prop::Vanilla, Prop::Flier, Card::Island])
            .hand(P0, &[UNSUMMON])
            .library(P0, &[Card::Plains; 3])
            .battlefield(P1, &[Card::Island])
            .hand(P1, &[UNSUMMON])
            .library(P1, &[Card::Plains; 3])
            .actions(&[
                THEM.casts(UNSUMMON),
                THEM.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                stack(1),
                ME.casts(UNSUMMON),
                ME.targets(Prop::Flier),
                Resolve,
                Resolve,
                ME.controls(AANG, 1),
                Resolve,
                ME.controls(SAVIOR, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(4, TurnStep::Upkeep),
                stack(1),
                Resolve,
                ME.controls(SAVIOR, 1),
            ]),
        // The Aang who returned is a new object, which the waiting trigger can't find.
        Scenario::new("an Aang blinked before the next upkeep isn't transformed")
            .interaction(&[UNSUMMON, Card::Cloudshift])
            .battlefield(P0, &[AANG, Prop::Vanilla, Card::Island, Card::Plains])
            .hand(P0, &[UNSUMMON, Card::Cloudshift])
            .library(P0, &[Card::Plains; 8])
            .library(P1, &[Card::Plains; 3])
            .actions(&[
                ME.casts(UNSUMMON),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.casts(Card::Cloudshift),
                Resolve,
                Resolve,
                ME.controls(AANG, 1),
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(AANG, 1),
                ME.controls(SAVIOR, 0),
            ]),
    ];
}
