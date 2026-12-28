// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursed Windbreaker {2}{U}
//! Artifact — Equipment
//!
//! When this Equipment enters, manifest dread, then attach this Equipment to that creature. (Look
//! at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature
//! and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature
//! card.)
//! Equipped creature has flying.
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CursedWindbreaker
    .abilities(&[
        when_enters(&sequence(&[manifest_dread(you()), attach(this(), those())])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Cursed Windbreaker attaches before the manifested creature turns face up",
    )
    .battlefield(P0, &[Card::Island; 5])
    .hand(P0, &[Card::CursedWindbreaker])
    .library(P0, &[Card::Plains, Prop::Vanilla, Card::Island])
    .actions(&[
        ME.casts(Card::CursedWindbreaker),
        Resolve,
        stack(1),
        Resolve,
        ME.deciding(DecisionKind::ChooseObject, 2),
        ME.picks(Prop::Vanilla),
        ME.face_down(Prop::Vanilla, 1),
        ME.pt(Prop::Vanilla, 2, 2),
        ME.has(Zone::Graveyard, Card::Plains, 1),
        Action::TurnFaceUp {
            player: P0,
            card: Prop::Vanilla,
        },
        ME.face_down(Prop::Vanilla, 0),
        ME.pt(Prop::Vanilla, 2, 1),
    ])];
}
