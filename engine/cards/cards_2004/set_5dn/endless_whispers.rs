// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Whispers {2}{B}{B}
//! Enchantment
//!
//! Each creature has "When this creature dies, choose target opponent. That player puts this card
//! from its owner's graveyard onto the battlefield under their control at the beginning of the next
//! end step."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndlessWhispers
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature()),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        // "That player puts this card ...": they perform the instruction, not the controller of
        // the delayed ability, which matters to what asks who put a permanent there.
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &for_each_player(
                Players::ThatPlayer,
                &put_onto_battlefield(&onto_battlefield_under(
                    carried_object(),
                    Players::ThatPlayer,
                )),
            ),
        ),
    ])
    .grants(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::opponent())
        .effect(&delay_with_player(
            1,
            Objects::TriggeredOnIn(Zone::Graveyard),
            target_player(),
        ))])
    .card();
