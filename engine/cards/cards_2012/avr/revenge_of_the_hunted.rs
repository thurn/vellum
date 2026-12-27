// Generated from the card store by `just card header`: notes go below the end marker.
//! Revenge of the Hunted {4}{G}{G}
//! Sorcery
//!
//! Until end of turn, target creature gets +6/+6 and gains trample, and all creatures able to block
//! it this turn do so.
//! Miracle {G} (You may cast this card for its miracle cost when you draw it if it's the first card
//! you drew this turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RevengeOfTheHunted
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(6, 6),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::MustBlock(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::miracle(),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Miracle(mana("{G}"))])
    .card();
