// Generated from the card store by `just card header`: notes go below the end marker.
//! Purphoros, Bronze-Blooded {4}{R}
//! Legendary Enchantment Creature — God, 7/6
//!
//! Indestructible
//! As long as your devotion to red is less than five, Purphoros isn't a creature.
//! Other creatures you control have haste.
//! {2}{R}: You may put a red creature card or an artifact creature card from your hand onto the
//! battlefield. Sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::PurphorosBronzeBlooded
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::RED,
                },
                Comparison::LessThan,
                Amount::Fixed(5),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::AnyOf(&[
                        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Types(Types::ARTIFACT),
                        ]),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            if_then(Condition::OnBattlefield(those()), &delay_with(3, those())),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
