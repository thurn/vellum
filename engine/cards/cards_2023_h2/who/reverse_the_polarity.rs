// Generated from the card store by `just card header`: notes go below the end marker.
//! Reverse the Polarity {1}{U}{U}
//! Instant
//!
//! Choose one —
//! • Counter all other spells.
//! • Switch each creature's power and toughness until end of turn.
//! • Creatures can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(permanents(creature())),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::ReverseThePolarity
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &counter(Objects::Other(&Objects::All {
                zone: Zone::Stack,
                filter: Filter::Any,
            })),
            &[],
        ),
        Mode::new(
            &modify(
                permanents(creature()),
                &[Modification::SwitchPt],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(&change_rule(&UNBLOCKABLE, Duration::EndOfTurn), &[]),
    ]))])
    .card();
