// Generated from the card store by `just card header`: notes go below the end marker.
//! Malakir Rebirth {B}
//! Instant
//!
//! Choose target creature. You lose 2 life. Until end of turn, that creature gains "When this
//! creature dies, return it to the battlefield tapped under its owner's control."
//!
//! Malakir Mire
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::PutOnto;

pub static CARD: CardDef = card_with_shape(
    Card::MalakirRebirth,
    PrintedShape::MalakirRebirth,
    &[
        Printed::MalakirRebirth
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    lose_life(you(), 2),
                    modify(target(), &[Modification::grant(0)], Duration::EndOfTurn),
                ]))])
            .grants(&[
                Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&PutOnto {
                    tapped: true,
                    ..onto_battlefield(Objects::TriggeredOnIn(Zone::Graveyard))
                })),
            ]),
        Printed::MalakirMire.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        ]),
    ],
);
