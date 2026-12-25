// Generated from the card store by `just card header`: notes go below the end marker.
//! Touch of Vitae {2}{G}
//! Instant
//!
//! Until end of turn, target creature gains haste and "{0}: Untap this creature. Activate only
//! once."
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread 88b56bd4289a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TouchOfVitae
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::AddKeywords(Keywords::HASTE),
                        Modification::grant(0),
                    ],
                    Duration::EndOfTurn,
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .grants(&[Ability::activated(Cost::mana(ManaCost::NONE))
        .activate_only_once()
        .effect(&Effect::Untap(this()))])
    .card();
