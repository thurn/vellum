// Generated from the card store by `just card header`: notes go below the end marker.
//! Tendril of the Mycotyrant {1}{G}
//! Creature — Fungus Wizard, 2/2
//!
//! {5}{G}{G}: Put seven +1/+1 counters on target noncreature land you control. It becomes a 0/0
//! Fungus creature with haste. It's still a land.
// End of the generated card header.
// Provisional (unread 8386483864c5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TendrilOfTheMycotyrant
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{G}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 7),
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Fungus),
                ],
                Duration::Indefinite,
            ),
            modify(
                target(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::Indefinite,
            ),
        ]))])
    .card();
