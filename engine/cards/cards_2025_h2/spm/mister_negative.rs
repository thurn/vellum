// Generated from the card store by `just card header`: notes go below the end marker.
//! Mister Negative {5}{W}{B}
//! Legendary Creature — Human Villain, 5/5
//!
//! Vigilance, lifelink
//! Darkforce Inversion — When Mister Negative enters, you may exchange life totals with target
//! opponent. If you lost life this way, draw that many cards.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MisterNegative
    .keywords(Keywords::LIFELINK.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            may(you(), &exchange_life(target_player())),
            if_then(
                Condition::Did,
                &Effect::Draw {
                    player: you(),
                    count: that_many(),
                },
            ),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Darkforce Inversion")])
    .card();
