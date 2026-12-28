// Generated from the card store by `just card header`: notes go below the end marker.
//! Murderous Spoils {5}{B}
//! Instant
//!
//! Destroy target nonblack creature. It can't be regenerated. You gain control of all Equipment
//! that were attached to it. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPMENT: Objects = was_attached_to_target(0, &Filter::Subtype(Subtype::Equipment));

pub static CARD: CardDef = Printed::MurderousSpoils
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ])))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            modify(EQUIPMENT, &[Modification::Control], Duration::Indefinite),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Murderous Spoils takes the Equipment the destroyed creature had")
                .at(2, P1, TurnStep::PrecombatMain)
                .hand(P0, &[Card::MurderousSpoils])
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .battlefield(P1, &[Card::Plains, Prop::Equipment, Prop::Vanilla])
                .actions(&[
                    THEM.activates(Prop::Equipment, 1),
                    Resolve,
                    THEM.passes(),
                    ME.casts(Card::MurderousSpoils),
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                    ME.controls(Prop::Equipment, 1),
                    THEM.controls(Prop::Equipment, 0),
                ]),
        ];
}
