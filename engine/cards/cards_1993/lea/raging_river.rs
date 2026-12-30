// Generated from the card store by `just card header`: notes go below the end marker.
//! Raging River {R}{R}
//! Enchantment
//!
//! Whenever one or more creatures you control attack, each defending player divides all creatures
//! without flying they control into a "left" pile and a "right" pile. Then, for each attacking
//! creature you control, choose "left" or "right." That creature can't be blocked this combat
//! except by creatures with flying and creatures in a pile with the chosen label.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creatures without flying".
static GROUNDED: Filter =
    Filter::All(&[creature(), Filter::Not(&Filter::Keywords(Keywords::FLYING))]);

/// "Attacking creature you control".
static YOUR_ATTACKERS: Filter = Filter::All(&[creature_you_control(), Filter::Attacking]);

pub static CARD: CardDef = Printed::RagingRiver
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        creature(),
        Declared::ANY,
    ))
    .effect(&sequence(&[
        divide_left_right(GROUNDED),
        label_attackers(Objects::All {
            zone: Zone::Battlefield,
            filter: YOUR_ATTACKERS,
        }),
        change_rule(
            &blocked_by(
                Objects::Those,
                BlockedBy::OnlyMatchingOrInPile(&Filter::Keywords(Keywords::FLYING)),
            ),
            Duration::EndOfCombat,
        ),
    ]))])
    .card();
