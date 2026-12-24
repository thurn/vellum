// Generated from the card store by `just card header`: notes go below the end marker.
//! Wreck Remover {4}
//! Artifact Creature — Construct, 3/4
//!
//! Whenever this creature enters or attacks, exile up to one target card from a graveyard. You gain
//! 1 life.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = sequence(&[exile(target()), gain_life(you(), 1)]);

pub static CARD: CardDef = Printed::WreckRemover
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::cycling(mana("{2}")),
    ])
    .card();
