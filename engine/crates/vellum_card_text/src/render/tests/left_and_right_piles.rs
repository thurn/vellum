//! "Left" and "right" piles of defending creatures, and the attackers only one of them may block.

use crate::continuous::{BlockedBy, Duration};
use crate::effect::build::{divide_left_right, label_attackers};
use crate::phrases::{blocked_by, creature_you_control};
use crate::prelude::*;
use crate::render::render_ability;

#[test]
fn the_restriction_follows_the_labels_of_the_attackers() {
    static CREATURES: Filter = Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
    ]);
    static ATTACKERS: Filter = Filter::All(&[creature_you_control(), Filter::Attacking]);
    static PILES: Effect = sequence(&[
        divide_left_right(CREATURES),
        label_attackers(permanents(ATTACKERS)),
        change_rule(
            &blocked_by(
                those(),
                BlockedBy::OnlyMatchingOrInPile(&Filter::Keywords(Keywords::FLYING)),
            ),
            Duration::EndOfCombat,
        ),
    ]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&PILES)),
        "Each defending player divides all creatures without flying they control into a \"left\" \
         pile and a \"right\" pile. Then, for each attacking creature you control, choose \
         \"left\" or \"right.\" That creature can't be blocked this combat except by creatures \
         with flying and creatures in a pile with the chosen label."
    );
}
