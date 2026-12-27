// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasury Thrull {4}{W}{B}
//! Creature — Thrull, 4/4
//!
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
//! Whenever this creature attacks, you may return target artifact, creature, or enchantment card
//! from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreasuryThrull
    .abilities(&[
        Ability::EXTORT,
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
    ])
    .card();
