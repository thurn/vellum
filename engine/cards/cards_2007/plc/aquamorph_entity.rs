// Generated from the card store by `just card header`: notes go below the end marker.
//! Aquamorph Entity {2}{U}{U}
//! Creature — Shapeshifter, */*
//!
//! As this creature enters or is turned face up, it becomes your choice of 5/1 or 1/5.
//! Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AquamorphEntity
    .excepts(&[
        CopyException(&[CopyChange::PowerToughness(5, 1)]),
        CopyException(&[CopyChange::PowerToughness(1, 5)]),
    ])
    .abilities(&[
        Ability::replacing(&Replacement::enters_as_form(&[
            ExceptIx::new(0),
            ExceptIx::new(1),
        ])),
        Ability::replacing(&Replacement::turned_face_up_as_form(&[
            ExceptIx::new(0),
            ExceptIx::new(1),
        ]))
        .in_paragraph_before(),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ENTITY: &str = Card::AquamorphEntity;
    const ISLAND: &str = Card::Island;
    const MASK: &str = Card::IllusionaryMask;

    /// Illusionary Mask and four Islands, with the Entity in hand.
    const fn masked(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[MASK])
            .battlefield(P0, &[MASK, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[ENTITY])
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Aquamorph Entity enters as a 5/1")
            .hand(P0, &[ENTITY])
            .battlefield(P0, &[ISLAND; 4])
            .actions(&[
                ME.casts(ENTITY),
                Resolve,
                ME.chooses_form(0),
                ME.pt(ENTITY, 5, 1),
            ]),
        Scenario::new("Aquamorph Entity enters face down then turns face up as a 1/5")
            .hand(P0, &[ENTITY])
            .battlefield(P0, &[ISLAND; 6])
            .actions(&[
                ME.casts_face(ENTITY, FaceIx::DOWN),
                Resolve,
                ME.pt(ENTITY, 2, 2),
                Action::TurnFaceUp {
                    player: P0,
                    card: ENTITY,
                },
                ME.chooses_form(1),
                ME.pt(ENTITY, 1, 5),
            ]),
        masked("Aquamorph Entity cast with Illusionary Mask chooses its form as it attacks")
            .actions(&[
                ME.activates(MASK, 0),
                ME.x(4),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, ENTITY),
                Resolve,
                ME.face_down(ENTITY, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ENTITY),
                ME.chooses_form(1),
                ME.face_down(ENTITY, 0),
                ME.pt(ENTITY, 1, 5),
            ]),
        masked("Aquamorph Entity cast with Illusionary Mask chooses its form as it blocks")
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(MASK, 0),
                ME.x(4),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, ENTITY),
                Resolve,
                ME.face_down(ENTITY, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::Blocker, ENTITY),
                ME.chooses_form(1),
                ME.face_down(ENTITY, 0),
                ME.pt(ENTITY, 1, 5),
            ]),
    ];
}
