// Generated from the card store by `just card header`: notes go below the end marker.
//! The Beamtown Bullies {1}{B}{R}{G}
//! Legendary Creature — Ogre Devil Warrior, 4/4
//!
//! Vigilance, haste
//! {T}: Target opponent whose turn it is puts target nonlegendary creature card from your graveyard
//! onto the battlefield under their control. It gains haste. Goad it. At the beginning of the next
//! end step, exile it. (Until your next turn, that creature attacks each combat if able and attacks
//! a player other than you if able.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PutOnto, SpecIx};

static UNDER_THEIR_CONTROL: PutOnto = onto_battlefield_under(
    Objects::Target(SpecIx::new(1)),
    Players::Target(SpecIx::new(0)),
);

pub static CARD: CardDef = Printed::TheBeamtownBullies
    .keywords(Keywords::HASTE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::TAP]))
            .targeting(&[
                TargetSpec::one(TargetKind::Player, Filter::ACTIVE_OPPONENT),
                TargetSpec::graveyard_card(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                    yours(),
                ])),
            ])
            .effect(&sequence(&[
                put_onto_battlefield(&UNDER_THEIR_CONTROL),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                goad(those()),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The creature given to the active opponent is exiled at their end step")
                .battlefield(P0, &[Card::TheBeamtownBullies])
                .graveyard(P0, &[Card::HillGiant])
                .at(1, P1, TurnStep::PrecombatMain)
                .actions(&[
                    ME.activates(Card::TheBeamtownBullies, 0),
                    THEM.controls(Card::HillGiant, 1),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    THEM.controls(Card::HillGiant, 0),
                    ME.has(Zone::Exile, Card::HillGiant, 1),
                ]),
        ];
}
