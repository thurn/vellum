// Generated from the card store by `just card header`: notes go below the end marker.
//! Jet's Brainwashing {R}
//! Sorcery
//!
//! Kicker {3}
//! Target creature can't block this turn. If this spell was kicked, gain control of that creature
//! until end of turn, untap it, and it gains haste until end of turn.
//! Create a Clue token.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

pub static CARD: CardDef = Printed::JetsBrainwashing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                duration: Duration::EndOfTurn,
            },
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &sequence(&[
                    modify(target(), &[Modification::Control], Duration::EndOfTurn),
                    Effect::Untap(target()),
                    modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::EndOfTurn,
                    ),
                ]),
            ),
            create_tokens(you(), &CLUE, 1),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&CLUE]);
