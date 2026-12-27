// Generated from the card store by `just card header`: notes go below the end marker.
//! Chemister's Trick {U}{R}
//! Instant
//!
//! Target creature you don't control gets -2/-0 until end of turn and attacks this turn if able.
//! Overload {3}{U}{R} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use vellum_card::CastingOption;

use crate::prelude::*;

const FILTER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

pub static CARD: CardDef = Printed::ChemistersTrick
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, FILTER))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(-2, 0)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::MustAttack(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::spell().effect(&sequence(&[
            modify(
                permanents(FILTER),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::MustAttack(permanents(FILTER)),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .casting(&[CastingOption::overload(mana("{3}{U}{R}"), 1)])
    .card();
