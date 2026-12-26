// Generated from the card store by `just card header`: notes go below the end marker.
//! You Come to a River {1}{U}
//! Instant
//!
//! Choose one —
//! • Fight the Current — Return target nonland permanent to its owner's hand.
//! • Find a Crossing — Target creature gets +1/+0 until end of turn and can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::YouComeToARiver
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::permanent(nonland())],
        )
        .costed(ManaCost::NONE, Some("Fight the Current")),
        Mode::new(
            &sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
                change_rule(&UNBLOCKABLE, Duration::EndOfTurn),
            ]),
            &[TargetSpec::creature()],
        )
        .costed(ManaCost::NONE, Some("Find a Crossing")),
    ]))])
    .card();
