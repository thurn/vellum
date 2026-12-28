// Generated from the card store by `just card header`: notes go below the end marker.
//! Imagecrafter {U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Choose a creature type other than Wall. Target creature becomes that type until end of
//! turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_WALL: &Filter = &Filter::Not(&Filter::Subtype(Subtype::Wall));

pub static CARD: CardDef = Printed::Imagecrafter
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            choose_creature_type_among(you(), NOT_WALL),
            modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::CreatureType,
                    set: true,
                }],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Of the types in this game (Human, Wizard, Wall and "another"), Wall is not offered.
        Scenario::new("Imagecrafter does not offer Wall")
            .interaction(&[Card::WallOfWood])
            .battlefield(P0, &[Card::Imagecrafter])
            // The land to play keeps P0's priority open, so the turn does not end first.
            .hand(P0, &[Card::Island])
            .battlefield(P1, &[Card::WallOfWood])
            .actions(&[
                ME.activates(Card::Imagecrafter, 0),
                ME.targets(Card::WallOfWood),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 3),
                ME.chooses_named("Wizard"),
                THEM.has_subtype(Card::WallOfWood, Subtype::Wizard, true),
                THEM.has_subtype(Card::WallOfWood, Subtype::Wall, false),
            ]),
    ];
}
