// Generated from the card store by `just card header`: notes go below the end marker.
//! Astor, Bearer of Blades {2}{R}{W}
//! Legendary Creature — Human Warrior, 4/4
//!
//! When Astor enters, look at the top seven cards of your library. You may reveal an Equipment or
//! Vehicle card from among them and put it into your hand. Put the rest on the bottom of your
//! library in a random order.
//! Equipment you control have equip {1}.
//! Vehicles you control have crew 1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AstorBearerOfBlades
    .abilities(&[
        when_enters(&dig(
            you(),
            7,
            Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::Subtype(Subtype::Vehicle),
            ]))),
            LibraryOrder::Random,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Subtype(Subtype::Vehicle), yours()])),
            condition: None,
            modifications: &[Modification::grant(1)],
        }),
    ])
    .grants(&[Ability::equip(mana("{1}")), Ability::crew(1)])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
