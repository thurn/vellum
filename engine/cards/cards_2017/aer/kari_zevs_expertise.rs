// Generated from the card store by `just card header`: notes go below the end marker.
//! Kari Zev's Expertise {1}{R}{R}
//! Sorcery
//!
//! Gain control of target creature or Vehicle until end of turn. Untap it. It gains haste until end
//! of turn.
//! You may cast a spell with mana value 2 or less from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KariZevsExpertise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Vehicle),
            ]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            may_cast_free(you(), cards_in(Zone::Hand, &you(), mana_value_at_most(2))),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
