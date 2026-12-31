// Generated from the card store by `just card header`: notes go below the end marker.
//! Rysorian Badger {2}{G}
//! Creature — Badger, 2/2
//!
//! Whenever this creature attacks and isn't blocked, you may exile up to two target creature cards
//! from defending player's graveyard. If you do, you gain 1 life for each card exiled this way and
//! this creature assigns no combat damage this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RysorianBadger
    .abilities(&[Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Owned(&Players::DefendingPlayer),
            ]),
        ))
        .effect(&sequence(&[
            may(you(), &exile(target())),
            if_then(
                if_you_do(),
                &sequence(&[
                    Effect::GainLife {
                        player: you(),
                        amount: Amount::Times(1, &Amount::ThatMany),
                    },
                    change_rule(
                        &assigns_combat_damage(Objects::This, Assigns::Nothing),
                        Duration::EndOfTurn,
                    ),
                ]),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
