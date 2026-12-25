// Generated from the card store by `just card header`: notes go below the end marker.
//! Twists and Turns {G}
//! Enchantment
//!
//! If a creature you control would explore, instead you scry 1, then that creature explores.
//! When this enchantment enters, target creature you control explores.
//! When a land you control enters, if you control seven or more lands, transform this enchantment.
//!
//! Mycoid Maze
//! Land — Cave
//!
//! (Transforms from Twists and Turns.)
//! {T}: Add {G}.
//! {3}{G}, {T}: Look at the top four cards of your library. You may reveal a creature card from
//! among them and put that card into your hand. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_YOU_CONTROL: Filter =
    Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]);

const LAND_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(LAND_YOU_CONTROL),
);

/// The land that enters counts among the seven, and the condition is checked again as the ability
/// resolves.
const SEVEN_LANDS: Condition = Condition::Compare(
    Amount::Count(&permanents(LAND_YOU_CONTROL)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = card_with_shape(
    Card::TwistsAndTurns,
    PrintedShape::TwistsAndTurns,
    &[
        Printed::TwistsAndTurns.abilities(&[
            Ability::replacing(&Replacement::scries_before_exploring(
                &creature_you_control(),
                1,
            )),
            when_enters(&explore(target())).target(&TargetSpec::permanent(creature_you_control())),
            Ability::triggered(&LAND_ENTERS)
                .only_if(&SEVEN_LANDS)
                .effect(&transform(this())),
        ]),
        Printed::MycoidMaze.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
            Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::TAP])).effect(&dig(
                you(),
                4,
                Taken::Choose(&may_reveal_into_hand(creature())),
                LibraryOrder::Random,
            )),
        ]),
    ],
);
