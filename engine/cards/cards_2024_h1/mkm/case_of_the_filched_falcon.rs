// Generated from the card store by `just card header`: notes go below the end marker.
//! Case of the Filched Falcon {U}
//! Enchantment — Case
//!
//! When this Case enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice
//! this token: Draw a card.")
//! To solve — You control three or more artifacts. (If unsolved, solve at the beginning of your end
//! step.)
//! Solved — {2}{U}, Sacrifice this Case: Put four +1/+1 counters on target noncreature artifact. It
//! becomes a 0/0 Bird creature with flying in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};

const YOUR_ARTIFACTS: Objects = permanents(Filter::All(&[Filter::Types(Types::ARTIFACT), yours()]));

const NONCREATURE_ARTIFACT: TargetSpec = TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    noncreature(),
]));

const THREE_ARTIFACTS: Condition = Condition::Compare(
    Amount::Count(&YOUR_ARTIFACTS),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::CaseOfTheFilchedFalcon
    .abilities(&[
        when_enters(&investigate()),
        Ability::to_solve(&THREE_ARTIFACTS),
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::SACRIFICE]))
            .target(&NONCREATURE_ARTIFACT)
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 4),
                modify(
                    target(),
                    &[
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Bird),
                        Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                    Duration::Indefinite,
                ),
            ]))
            .solved(),
    ])
    .card()
    .creating(&[&CLUE]);
