// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterbender's Restoration {U}{U}
//! Instant — Lesson
//!
//! As an additional cost to cast this spell, waterbend {X}. (While paying a waterbend cost, you can
//! tap your artifacts and creatures to help. Each one pays for {1}.)
//! Exile X target creatures you control. Return those cards to the battlefield under their owner's
//! control at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterbendersRestoration
    .additional_cost(&[CostPart::OneOf(&[Cost::of(
        ManaCost::X,
        &[CostPart::waterbend_x()],
    )])])
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RESTORATION: &str = Card::WaterbendersRestoration;

    pub const SCENARIOS: &[Scenario] = &[
        // X is 2, one paid by a creature and one by an Island. The card exiled before stays there.
        Scenario::new("Waterbender's Restoration returns only the X creatures it exiled")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::GreenCreature,
                    Prop::GreenWhiteCreature,
                    Prop::Vanilla,
                ],
            )
            .exile(P0, &[Prop::Flier])
            .hand(P0, &[RESTORATION])
            .actions(&[
                ME.casts(RESTORATION),
                ME.x(2),
                ME.targets(Prop::GreenCreature),
                ME.targets(Prop::GreenWhiteCreature),
                ME.chooses(DecisionKind::ManaPayment, Prop::Vanilla),
                ME.answers(DecisionKind::ManaPayment, Pick::Done),
                ME.tapped(Card::Island, 3),
                ME.tapped(Prop::Vanilla, 1),
                Resolve,
                ME.has_cards(Zone::Exile, 3),
                ME.controls(Prop::Vanilla, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                ME.controls(Prop::GreenWhiteCreature, 1),
                ME.has(Zone::Exile, Prop::Flier, 1),
            ]),
        Scenario::new("Waterbender's Restoration with X 0 exiles nothing")
            .battlefield(P0, &[Card::Island, Card::Island, Prop::Vanilla])
            .hand(P0, &[RESTORATION])
            .actions(&[
                ME.casts(RESTORATION),
                ME.x(0),
                ME.tapped(Prop::Vanilla, 0),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, RESTORATION, 1),
            ]),
        // Thalia's {1} is no part of the waterbend cost (see CR 701.67b). With X 1 one creature
        // taps and the third Island pays the tax.
        Scenario::new("Waterbender's Restoration taps creatures for X and not for a tax")
            .interaction(&[Card::ThaliaGuardianOfThraben])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::GreenCreature,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Card::ThaliaGuardianOfThraben])
            .hand(P0, &[RESTORATION])
            .actions(&[
                ME.casts(RESTORATION),
                ME.deciding(DecisionKind::X, 3),
                ME.x(1),
                ME.targets(Prop::GreenCreature),
                ME.chooses(DecisionKind::ManaPayment, Prop::Vanilla),
                ME.tapped(Card::Island, 3),
                ME.tapped(Prop::Vanilla, 1),
                Resolve,
                ME.has(Zone::Exile, Prop::GreenCreature, 1),
            ]),
        // The creature taken from the opponent goes back to them, since they own it.
        Scenario::new("Waterbender's Restoration returns a stolen creature to its owner")
            .interaction(&[Card::ControlMagic])
            .battlefield(P0, &[Card::Island; 6])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::ControlMagic, RESTORATION])
            .actions(&[
                ME.casts(Card::ControlMagic),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.casts(RESTORATION),
                ME.x(1),
                // The stolen creature is the only target, and taps for the X.
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
                ME.controls(Prop::Vanilla, 0),
            ]),
    ];
}
