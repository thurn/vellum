// Generated from the card store by `just card header`: notes go below the end marker.
//! Claim the Firstborn {R}
//! Sorcery
//!
//! Gain control of target creature with mana value 3 or less until end of turn. Untap that
//! creature. It gains haste until end of turn.
// End of the generated card header.
// Provisional (unread ca6f6b48a154, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClaimTheFirstborn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
