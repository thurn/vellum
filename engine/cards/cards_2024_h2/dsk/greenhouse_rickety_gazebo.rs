// Generated from the card store by `just card header`: notes go below the end marker.
//! Greenhouse {2}{G}
//! Enchantment — Room
//!
//! Lands you control have "{T}: Add one mana of any color."
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Rickety Gazebo {3}{G}
//! Enchantment — Room
//!
//! When you unlock this door, mill four cards, then return up to two permanent cards from among
//! them to your hand.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::GreenhouseRicketyGazebo,
    &halves(
        Printed::Greenhouse
            .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[land(), yours()])),
                condition: None,
                modifications: &[Modification::grant(0)],
            })]),
        Printed::RicketyGazebo.abilities(&[when_unlocked(&sequence(&[
            mill(you(), 4),
            Effect::ChooseCards {
                player: you(),
                among: Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
                count: Amount::Fixed(2),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Look).places(Place::Hand, Place::None),
            },
            return_to_hand(those()),
        ]))]),
    ),
));
