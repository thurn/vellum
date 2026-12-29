// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Augur {3}{B}
//! Creature — Zombie Wizard, 4/2
//!
//! When this creature dies, you draw X cards and you lose X life, where X is the number of creature
//! cards in target player's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpseAugur
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .where_x()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &target_player(),
                    Filter::Types(Types::CREATURE),
                )),
            },
            Effect::LoseLife {
                player: you(),
                amount: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &target_player(),
                    Filter::Types(Types::CREATURE),
                )),
            },
        ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
