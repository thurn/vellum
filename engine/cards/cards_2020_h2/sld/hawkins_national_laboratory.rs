// Generated from the card store by `just card header`: notes go below the end marker.
//! Hawkins National Laboratory
//! Legendary Land
//!
//! {T}: Add {C}.
//! {4}, {T}: Investigate. (Create a colorless Clue artifact token with "{2}, Sacrifice this
//! artifact: Draw a card.")
//! At the beginning of your end step, if you sacrificed three or more Clues this turn, transform
//! Hawkins National Laboratory.
//!
//! The Upside Down
//! Legendary Land
//!
//! When this land transforms into The Upside Down, return target creature card from your graveyard
//! to the battlefield.
//! When the creature put onto the battlefield with The Upside Down leaves the battlefield,
//! transform The Upside Down.
//! {T}, Pay 1 life: Add {B}.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};
use vellum_card::{Subject, TriggerEvent};

static CLUES: Filter = Filter::Subtype(Subtype::Clue);

pub static CARD: CardDef = card_with_shape(
    Card::HawkinsNationalLaboratory,
    PrintedShape::HawkinsNationalLaboratory,
    &[
        Printed::HawkinsNationalLaboratory.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&investigate()),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Tally(
                        Players::You,
                        Tally::SacrificedMatching(&CLUES),
                        Span::ThisTurn,
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ))
                .effect(&transform(this())),
        ]),
        Printed::TheUpsideDown.abilities(&[
            Ability::triggered(&Trigger::transforms(Subject::This))
                .target(&TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ))
                .effect(&put_onto_battlefield(&PutOnto {
                    linked: true,
                    ..onto_battlefield(target())
                })),
            Ability::triggered(&Trigger::of(
                TriggerEvent::Leaves,
                Subject::A(Filter::OneOf(&Objects::PutOntoBattlefieldWithThis)),
            ))
            .effect(&transform(this())),
            Ability::mana(
                Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
                ManaSet::one(ManaColor::Black),
            ),
        ]),
    ],
)
.creating(&[&CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LAB: &str = Card::HawkinsNationalLaboratory;
    const UPSIDE_DOWN: &str = "The Upside Down";
    const CLUE: Permanent = Permanent::token("Clue Token");
    const CRACK: Action = ME.activates("Clue Token", 0);

    /// The lab, three Clues and the mana to sacrifice them all.
    const CLUES: &[Permanent] = &[
        CLUE,
        CLUE,
        CLUE,
        Permanent::new(Card::Swamp),
        Permanent::new(Card::Swamp),
        Permanent::new(Card::Swamp),
        Permanent::new(Card::Swamp),
        Permanent::new(Card::Swamp),
        Permanent::new(Card::Swamp),
        Permanent::new(Card::Swamp),
        Permanent::new(Card::Plains),
    ];

    /// The end step, in which the lab transforms and returns the creature card.
    const FLIPPED: Scenario = Scenario::setup()
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[LAB, Prop::Vanilla])
        .permanents(P0, CLUES)
        .graveyard(P0, &[Prop::GreenCreature])
        .library(P0, &[Card::Island; 5]);

    pub const SCENARIOS: &[Scenario] = &[
        // Vanilla was there already: only the creature that the land returned matters.
        FLIPPED
            .titled("The Upside Down transforms back once the creature it returned leaves")
            .interaction(&[Card::Cloudshift])
            .hand(P0, &[Card::Cloudshift])
            .actions(&[
                CRACK,
                Resolve,
                CRACK,
                Resolve,
                CRACK,
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(UPSIDE_DOWN, 1),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                ME.casts(Card::Cloudshift),
                ME.targets(Prop::GreenCreature),
                Resolve,
                Resolve,
                ME.controls(LAB, 1),
                ME.controls(Prop::GreenCreature, 1),
            ]),
        FLIPPED
            .titled("The Upside Down stays when another creature leaves")
            .interaction(&[Card::Cloudshift])
            .hand(P0, &[Card::Cloudshift])
            .actions(&[
                CRACK,
                Resolve,
                CRACK,
                Resolve,
                CRACK,
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                Resolve,
                ME.casts(Card::Cloudshift),
                ME.targets(Prop::Vanilla),
                Resolve,
                stack(0),
                ME.controls(UPSIDE_DOWN, 1),
            ]),
        FLIPPED
            .titled("Hawkins National Laboratory stays after two sacrificed Clues")
            .actions(&[
                CRACK,
                Resolve,
                CRACK,
                Resolve,
                advance_to(1, TurnStep::End),
                stack(0),
                ME.controls(LAB, 1),
            ]),
    ];
}
