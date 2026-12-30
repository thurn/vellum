// Generated from the card store by `just card header`: notes go below the end marker.
//! Senator Peacock {3}{U}{U}
//! Legendary Creature — Human Advisor, 3/4
//!
//! Artifacts you control are Clues in addition to their other types and have "{2}, Sacrifice this
//! artifact: Draw a card."
//! Whenever you sacrifice a Clue, target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever you sacrifice a Clue".
const SACRIFICES_A_CLUE: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::A(Filter::Subtype(Subtype::Clue)),
);

pub static CARD: CardDef = Printed::SenatorPeacock
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Clue),
                Modification::grant(0),
            ],
        }),
        Ability::triggered(&SACRIFICES_A_CLUE)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
