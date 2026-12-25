// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Monastery
//! Land
//!
//! {T}: Add {C}.
//! Threshold — {G}{W}: This land becomes a 4/4 green and white Insect Monk creature with first
//! strike until end of turn. It's still a land. Activate only if there are seven or more cards in
//! your graveyard.
// End of the generated card header.
// Provisional (unread 4a81387fc54e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NantukoMonastery
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{G}{W}")))
            .only_if(&Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::SetColors(Colors::GREEN.union(Colors::WHITE)),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Insect),
                    Modification::AddSubtype(Subtype::Monk),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
