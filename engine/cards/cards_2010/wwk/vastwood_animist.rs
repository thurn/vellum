// Generated from the card store by `just card header`: notes go below the end marker.
//! Vastwood Animist {2}{G}
//! Creature — Elf Shaman Ally, 1/1
//!
//! {T}: Target land you control becomes an X/X Elemental creature until end of turn, where X is the
//! number of Allies you control. It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ALLIES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Ally),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::VastwoodAnimist
    .abilities(&[Ability::activated(Cost::TAP)
        .where_x()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ])))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetBasePt(&ALLIES, &ALLIES),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Elemental),
                ],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the animated land keeps its size when another Ally arrives")
                .interaction(&[Card::HarabazDruid])
                .battlefield(
                    P0,
                    &[
                        Card::VastwoodAnimist,
                        Card::Plains,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .hand(P0, &[Card::HarabazDruid])
                .actions(&[
                    ME.activates(Card::VastwoodAnimist, 0),
                    ME.targets(Card::Plains),
                    Resolve,
                    ME.pt(Card::Plains, 1, 1),
                    ME.casts(Card::HarabazDruid),
                    Resolve,
                    ME.pt(Card::Plains, 1, 1),
                ]),
        ];
}
