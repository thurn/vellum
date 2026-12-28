// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellbinder {3}
//! Artifact — Equipment
//!
//! Imprint — When this Equipment enters, you may exile an instant card from your hand.
//! Whenever equipped creature deals combat damage to a player, you may copy the exiled card. If you
//! do, you may cast the copy without paying its mana cost.
//! Equip {4}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Spellbinder
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .imprint()
            .effect(&sequence(&[
                may_choose(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::INSTANT)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile_linked(those()),
            ])),
        Ability::triggered(&Trigger::deals_damage(
            vellum_card::Subject::AttachedTo,
            vellum_card::Dealing::Combat,
            vellum_card::DealtTo::Player,
        ))
        .effect(&may_cast_any_number_of_copies(
            you(),
            exiled_with_this(),
            &CastTerms::FREE,
        )),
        Ability::equip(mana("{4}")),
    ])
    .card();
