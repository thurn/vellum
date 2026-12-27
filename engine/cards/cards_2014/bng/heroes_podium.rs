// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroes' Podium {5}
//! Legendary Artifact
//!
//! Each legendary creature you control gets +1/+1 for each other legendary creature you control.
//! {X}, {T}: Look at the top X cards of your library. You may reveal a legendary creature card from
//! among them and put it into your hand. Put the rest on the bottom of your library in a random
//! order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY_CREATURES_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Supertypes(Supertypes::LEGENDARY),
]);

/// "For each other legendary creature you control": all of them but the one getting the bonus.
static OTHERS: Amount = Amount::Count(&Objects::ExceptThose(&permanents(
    LEGENDARY_CREATURES_YOU_CONTROL,
)));

pub static CARD: CardDef = Printed::HeroesPodium
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(LEGENDARY_CREATURES_YOU_CONTROL),
            condition: None,
            modifications: &[Modification::plus_pt_by(&OTHERS, &OTHERS)],
        }),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP])).effect(&dig_looking(
            you(),
            Amount::X,
            Taken::Choose(&may_reveal_into_hand(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))),
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .card();
