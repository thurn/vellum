// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Doom {4}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has deathtouch and indestructible.
//! Morph—Sacrifice another creature. (You may cast this card face down as a 2/2 creature for {3}.
//! Turn it face up any time for its morph cost.)
//! As this Aura is turned face up, you may attach it to a creature.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftOfDoom
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE),
            )],
        }),
        Ability::replacing(&Replacement::turned_face_up_attached(&creature())),
    ])
    .casting(&[CastingOption::Morph(Cost::of_parts(&[
        CostPart::sacrifice_another(creature()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIFT: &str = Card::GiftOfDoom;
    const TURN_UP: Action = Action::TurnFaceUp {
        player: P0,
        card: GIFT,
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Gift of Doom is attached to a creature as it is turned face up")
            .permanents(P0, &[Permanent::new(GIFT).face_down()])
            .battlefield(P0, &[Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                TURN_UP,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.chooses(DecisionKind::ChooseUpTo, Prop::GreenCreature),
                stack(0),
                ME.creature(GIFT, false),
                ME.controls(GIFT, 1),
            ]),
        Scenario::new("Gift of Doom that is not attached goes to the graveyard")
            .permanents(P0, &[Permanent::new(GIFT).face_down()])
            .battlefield(P0, &[Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                TURN_UP,
                ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
                ME.has(Zone::Graveyard, GIFT, 1),
                ME.controls(GIFT, 0),
            ]),
    ];
}
