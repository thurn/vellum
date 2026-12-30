// Generated from the card store by `just card header`: notes go below the end marker.
//! Inquisitor Greyfax {1}{W}{U}{B}
//! Legendary Creature — Human Inquisitor, 3/3
//!
//! Vigilance
//! Unquestionable Wisdom — Other creatures you control get +1/+0 and have vigilance.
//! Hunt for Heresy — {1}, {T}: Tap target creature an opponent controls. Investigate. (Create a
//! Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::InquisitorGreyfax
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[Effect::Tap(target()), investigate()])),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Unquestionable Wisdom"),
        FlavorWord::new(1, "Hunt for Heresy"),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
