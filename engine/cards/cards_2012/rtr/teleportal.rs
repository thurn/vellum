// Generated from the card store by `just card header`: notes go below the end marker.
//! Teleportal {U}{R}
//! Sorcery
//!
//! Target creature you control gets +1/+0 until end of turn and can't be blocked this turn.
//! Overload {3}{U}{R} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use vellum_card::CastingOption;

use crate::prelude::*;

const FILTER: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::Teleportal
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, FILTER))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::spell().effect(&sequence(&[
            modify(
                permanents(FILTER),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(permanents(FILTER)),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .casting(&[CastingOption::overload(mana("{3}{U}{R}"), 1)])
    .card();
