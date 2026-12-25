// Generated from the card store by `just card header`: notes go below the end marker.
//! Queen of Ice {2}{U}
//! Creature — Human Noble Wizard, 2/3
//!
//! Whenever this creature deals combat damage to a creature, tap that creature. It doesn't untap
//! during its controller's next untap step.
//!
//! Rage of Winter {1}{U}
//! Sorcery — Adventure
//!
//! Tap target creature. It doesn't untap during its controller's next untap step. (Then exile this
//! card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread fa60972b58e3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::QueenOfIce,
    PrintedShape::QueenOfIce,
    &[
        Printed::QueenOfIce
            .abilities(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&sequence(
                    &[Effect::Tap(that_card()), skip_next_untap(that_card())],
                )),
            ])
            .wordings(&[Wording::of(0).joined(&[Join::Stop]).refers(&[
                (1, Reference::That(ReferenceNoun::Creature)),
                (2, Reference::It),
                (3, Reference::It),
            ])]),
        Printed::RageOfWinter
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    Effect::Tap(target()),
                    skip_next_untap(target()),
                ]))])
            .wordings(&[Wording::of(0)
                .joined(&[Join::Stop])
                .refers(&[(0, Reference::It)])]),
    ],
);
