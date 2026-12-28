// Generated from the card store by `just card header`: notes go below the end marker.
//! The Cloning of Shredder {4}{B}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Exile target creature card from your graveyard. Create a token that's a copy of it, except
//! it isn't legendary and is a Mutant in addition to its other types.
//! II, III — Create a token that's a copy of a card exiled with this Saga, except it isn't
//! legendary and is a Mutant in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MUTANT_COPY: ExceptIx = ExceptIx::new(0);

pub static CARD: CardDef = Printed::TheCloningOfShredder
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                exile_linked(target()),
                create_copy_except(you(), those(), MUTANT_COPY),
            ])),
        Ability::chapters::<2, 3>().effect(&sequence(&[
            choose(
                you(),
                exiled_with_this(),
                Prompt::new(Purpose::Choose).most(1),
            ),
            create_copy_except(you(), those(), MUTANT_COPY),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
        CopyChange::AddSubtype(Subtype::Mutant),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLONING: &str = Card::TheCloningOfShredder;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Cloning of Shredder copies the exiled card again without moving it")
                .battlefield(P0, &[Card::Swamp; 6])
                .hand(P0, &[CLONING])
                .graveyard(P0, &[Prop::Vanilla])
                .library(P0, &[Card::Swamp; 4])
                .library(P1, &[Card::Island; 4])
                .actions(&[
                    ME.casts(CLONING),
                    Resolve,
                    Resolve,
                    advance_to(3, TurnStep::PrecombatMain),
                    Resolve,
                    advance_to(3, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(5, TurnStep::PrecombatMain),
                    Resolve,
                    ME.controls(Prop::Vanilla, 3),
                    ME.has_subtype(Prop::Vanilla, Subtype::Mutant, true),
                    ME.has(Zone::Exile, Prop::Vanilla, 1),
                    ME.has(Zone::Graveyard, CLONING, 1),
                ]),
        ];
}
