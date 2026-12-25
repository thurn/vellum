// Generated from the card store by `just card header`: notes go below the end marker.
//! Glorfindel, Dauntless Rescuer {2}{G}
//! Legendary Creature — Elf Noble, 3/2
//!
//! Whenever you scry, choose one and Glorfindel gets +1/+1 until end of turn.
//! • Glorfindel must be blocked this turn if able.
//! • Glorfindel can't be blocked by more than one creature each combat this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MUST_BE_BLOCKED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustBeBlocked(Objects::This),
    when: When::AsUsual,
};

static AT_MOST_ONE_BLOCKER: RuleChange = blocked_by(Objects::This, BlockedBy::AtMost(1));

pub static CARD: CardDef = Printed::GlorfindelDauntlessRescuer
    .abilities(&[Ability::triggered(&Trigger::scries(Players::You))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))
        .choosing(&Modal::choose_one(&[
            Mode::new(&change_rule(&MUST_BE_BLOCKED, Duration::EndOfTurn), &[]),
            Mode::new(&change_rule(&AT_MOST_ONE_BLOCKER, Duration::EndOfTurn), &[]),
        ]))])
    .card();
