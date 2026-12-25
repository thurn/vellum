// Generated from the card store by `just card header`: notes go below the end marker.
//! Soraya the Falconer {1}{W}{W}
//! Legendary Creature — Human, 2/2
//!
//! Bird creatures get +1/+1.
//! {1}{W}: Target Bird creature gains banding until end of turn. (Any creatures with banding, and
//! up to one without, can attack in a band. Bands are blocked as a group. If any creatures with
//! banding a player controls are blocking or being blocked by a creature, that player divides that
//! creature's combat damage, not its controller, among any of the creatures it's being blocked by
//! or is blocking.)
// End of the generated card header.
// Provisional (unread d3520b51dd0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorayaTheFalconer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Bird),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Bird),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::BANDING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
