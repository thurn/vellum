// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon, Martial Paragon {4}{W}
//! Legendary Planeswalker — Gideon, loyalty 5
//!
//! +2: Untap all creatures you control. Those creatures get +1/+1 until end of turn.
//! 0: Until end of turn, Gideon becomes a 5/5 Human Soldier creature with indestructible that's
//! still a planeswalker. Prevent all damage that would be dealt to him this turn.
//! −10: Creatures you control get +2/+2 until end of turn. Tap all creatures your opponents
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const YOUR_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::GideonMartialParagon
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&sequence(&[
            Effect::Untap(permanents(YOUR_CREATURES)),
            modify(
                permanents(YOUR_CREATURES),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Human),
                    Modification::AddSubtype(Subtype::Soldier),
                ],
                Duration::EndOfTurn,
            ),
            prevent_damage(
                Recipients::Permanents(this()),
                Prevention::All,
                None,
                PreventSide::To,
                false,
            ),
        ])),
        Ability::activated(Cost::loyalty(-10)).effect(&sequence(&[
            modify(
                permanents(YOUR_CREATURES),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
        ])),
    ])
    .card();
