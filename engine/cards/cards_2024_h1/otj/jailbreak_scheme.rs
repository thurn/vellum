// Generated from the card store by `just card header`: notes go below the end marker.
//! Jailbreak Scheme {U}
//! Sorcery
//!
//! Spree (Choose one or more additional costs.)
//! + {3} — Put a +1/+1 counter on target creature. It can't be blocked this turn.
//! + {2} — Target artifact or creature's owner puts it on their choice of the top or bottom of
//!   their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JailbreakScheme
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(
            &sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ]),
            &[TargetSpec::creature()],
        )
        .costed(mana("{3}"), None),
        Mode::new(
            &put_into_library(target(), LibraryPosition::TopOrBottom),
            &[TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                creature(),
            ]))],
        )
        .costed(mana("{2}"), None),
    ]))])
    .card();
