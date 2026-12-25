// Generated from the card store by `just card header`: notes go below the end marker.
//! Turtle Lair
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a Ninja or Turtle spell.
//! {3}, {T}: Target Ninja or Turtle can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 6ff143a617e5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurtleLair
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::AnyOf(&[
                Filter::Subtype(Subtype::Ninja),
                Filter::Subtype(Subtype::Turtle),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Ninja),
                    Filter::Subtype(Subtype::Turtle),
                ]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
