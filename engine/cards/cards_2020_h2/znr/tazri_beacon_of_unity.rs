// Generated from the card store by `just card header`: notes go below the end marker.
//! Tazri, Beacon of Unity {4}{W}
//! Legendary Creature — Human Warrior, 4/6
//!
//! This spell costs {1} less to cast for each creature in your party.
//! {2/U}{2/B}{2/R}{2/G}: Look at the top six cards of your library. You may reveal up to two
//! Cleric, Rogue, Warrior, Wizard, and/or Ally cards from among them and put them into your hand.
//! Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TazriBeaconOfUnity
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Party(Players::You)),
        ))
        .on_the_stack(),
        Ability::activated(Cost::mana(mana("{2/U}{2/B}{2/R}{2/G}"))).effect(&dig_choose(
            you(),
            6,
            &Choose {
                count: 2,
                up_to: true,
                filter: Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Cleric),
                    Filter::Subtype(Subtype::Rogue),
                    Filter::Subtype(Subtype::Warrior),
                    Filter::Subtype(Subtype::Wizard),
                    Filter::Subtype(Subtype::Ally),
                ]),
                to: PutTo::Hand { reveal: true },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .card();
