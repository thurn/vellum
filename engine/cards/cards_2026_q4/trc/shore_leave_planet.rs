// Generated from the card store by `just card header`: notes go below the end marker.
//! Shore Leave Planet
//! Land — Planet
//!
//! This land enters tapped.
//! {T}: Add {U}.
//! {4}{U}: This land becomes a copy of target creature you control until end of turn, except it
//! isn't legendary and it's a Robot artifact in addition to its other types.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShoreLeavePlanet
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::mana(mana("{4}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::BecomeCopy {
                objects: this(),
                of: target(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            }),
    ])
    .wordings(&[Wording::of(2).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
        CopyChange::AddSubtype(Subtype::Robot),
        CopyChange::AddCardTypes(Types::ARTIFACT),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The land becomes the creature until the turn ends.
        Scenario::new("becomes a copy until end of turn")
            .permanents(
                P0,
                &[
                    Permanent::new(Card::ShoreLeavePlanet),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::GrizzlyBears).sick(),
                ],
            )
            .actions(&[
                ME.activates(Card::ShoreLeavePlanet, 2),
                Resolve,
                ME.controls(Card::GrizzlyBears, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(Card::GrizzlyBears, 1),
            ]),
    ];
}
