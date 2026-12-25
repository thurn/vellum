// Generated from the card store by `just card header`: notes go below the end marker.
//! Koth, Fire of Resistance {2}{R}{R}
//! Legendary Planeswalker — Koth, loyalty 4
//!
//! +2: Search your library for a basic Mountain card, reveal it, put it into your hand, then
//! shuffle.
//! −3: Koth deals damage to target creature equal to the number of Mountains you control.
//! −7: You get an emblem with "Whenever a Mountain you control enters, this emblem deals 4 damage
//! to any target."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Mountain),
        Filter::Whose(&Players::You),
    ])),
);
pub static EMBLEM: CardDef = card(
    "Koth, Fire of Resistance Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4))])],
);

pub static CARD: CardDef = Printed::KothFireOfResistance
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&search(
            you(),
            Filter::All(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::loyalty(-3))
            .recipient_first()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::You),
                ]))),
            }),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);
