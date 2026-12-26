// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiked Ripsaw {2}{G}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+3.
//! Whenever equipped creature attacks, you may sacrifice a Forest. If you do, that creature gains
//! trample until end of turn.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPPED_ATTACKS: Trigger =
    Trigger::of(TriggerEvent::Attacks, vellum_card::Subject::AttachedTo);

pub static CARD: CardDef = Printed::SpikedRipsaw
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::triggered(&EQUIPPED_ATTACKS).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Subtype(Subtype::Forest), 1),
            ),
            if_then(
                Condition::Did,
                &modify(
                    Objects::TriggeredOn,
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
        Ability::equip(mana("{3}")),
    ])
    .card();
