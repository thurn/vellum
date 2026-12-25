// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of Freyalise {3}{G}{G}{G}
//! Creature — Elf Druid, 3/3
//!
//! When this creature enters, you may sacrifice another creature. If you do, you gain X life and
//! draw X cards, where X is that creature's power.
//!
//! Garden of Freyalise
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DiscipleOfFreyalise,
    PrintedShape::DiscipleOfFreyalise,
    &[
        Printed::DiscipleOfFreyalise
            .abilities(&[Ability::triggered(&Trigger::ENTERS)
                .where_x()
                .effect(&sequence(&[
                    may(
                        you(),
                        &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
                    ),
                    if_then(
                        Condition::Did,
                        &sequence(&[
                            Effect::GainLife {
                                player: you(),
                                amount: Amount::Power(Objects::Sacrificed),
                            },
                            Effect::Draw {
                                player: you(),
                                count: Amount::Power(Objects::Sacrificed),
                            },
                        ]),
                    ),
                ]))])
            .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])]),
        Printed::GardenOfFreyalise.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        ]),
    ],
);
