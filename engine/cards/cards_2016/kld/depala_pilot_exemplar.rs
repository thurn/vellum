// Generated from the card store by `just card header`: notes go below the end marker.
//! Depala, Pilot Exemplar {1}{R}{W}
//! Legendary Creature — Dwarf Pilot, 3/3
//!
//! Other Dwarves you control get +1/+1.
//! Each Vehicle you control gets +1/+1 as long as it's a creature.
//! Whenever Depala becomes tapped, you may pay {X}. If you do, reveal the top X cards of your
//! library, put all Dwarf and Vehicle cards from among them into your hand, then put the rest on
//! the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DepalaPilotExemplar
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                yours(),
                Filter::Subtype(Subtype::Dwarf),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        // A Vehicle gets the bonus only while something has made it a creature (CR 301.7).
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                yours(),
                Filter::Subtype(Subtype::Vehicle),
                creature(),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&sequence(&[
            may_pay(you(), mana("{X}")),
            if_then(
                if_you_do(),
                &Effect::Dig {
                    player: Players::You,
                    library: None,
                    look: Amount::X,
                    take: Taken::RevealAllMatching {
                        filter: Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Dwarf),
                            Filter::Subtype(Subtype::Vehicle),
                        ]),
                        to: PutTo::Hand { reveal: false },
                    },
                    top: 0,
                    top_optional: false,
                    rest: LibraryRest::Bottom(LibraryOrder::Random),
                },
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
