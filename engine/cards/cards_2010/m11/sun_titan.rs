// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun Titan {4}{W}{W}
//! Creature — Giant, 6/6
//!
//! Vigilance
//! Whenever this creature enters or attacks, you may return target permanent card with mana value 3
//! or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 522c05ef7e04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = may(you(), &return_to_battlefield(target()));

pub static CARD: CardDef = Printed::SunTitan
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
