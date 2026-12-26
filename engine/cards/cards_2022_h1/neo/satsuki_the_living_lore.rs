// Generated from the card store by `just card header`: notes go below the end marker.
//! Satsuki, the Living Lore {G}{W}
//! Legendary Creature — Human Druid, 1/3
//!
//! {T}: Put a lore counter on each Saga you control. Activate only as a sorcery.
//! When Satsuki dies, choose up to one —
//! • Return target Saga or enchantment creature you control to its owner's hand.
//! • Return target Saga card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 3f89bcf3c024, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SatsukiTheLivingLore
    .abilities(&[
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .effect(&add_counters(
                permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Saga),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::Lore,
                1,
            )),
        Ability::triggered(&Trigger::DIES).choosing(&Modal::choose(
            ModeCount::up_to(&Amount::Fixed(1), 2),
            &[
                Mode::new(
                    &return_to_hand(target()),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::AnyOf(&[
                            Filter::All(&[
                                Filter::Subtype(Subtype::Saga),
                                Filter::Whose(&Players::You),
                            ]),
                            Filter::All(&[
                                Filter::Types(Types::ENCHANTMENT),
                                Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::You),
                            ]),
                        ]),
                    )],
                ),
                Mode::new(
                    &return_to_hand(target()),
                    &[TargetSpec::one(
                        TargetKind::GraveyardCard,
                        Filter::All(&[
                            Filter::Subtype(Subtype::Saga),
                            Filter::Whose(&Players::You),
                        ]),
                    )],
                ),
            ],
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
