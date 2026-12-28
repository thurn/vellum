// Generated from the card store by `just card header`: notes go below the end marker.
//! Roads Go Ever, Ever On {1}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Search your library for up to two basic Plains cards, exile them, then shuffle. You gain 2
//! life.
//! II, III — Put a card exiled with this Saga into its owner's hand.
//! IV — Whenever you attack this turn, target creature you control gets +1/+1 until end of turn for
//! each Plains you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PLAINS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Plains),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::RoadsGoEverEverOn
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            Effect::Search {
                player: Players::You,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                count: Amount::Fixed(2),
                found: Found::ExileWithThis,
            },
            gain_life(you(), 2),
        ])),
        Ability::chapters::<2, 3>().effect(&sequence(&[
            choose(
                you(),
                exiled_with_this(),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::chapter(4).effect(&grant_trigger(3)),
        Ability::triggered(&Trigger::attack(Players::You).until(Duration::EndOfTurn))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(&PLAINS, &PLAINS)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
