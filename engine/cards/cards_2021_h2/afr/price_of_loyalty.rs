// Generated from the card store by `just card header`: notes go below the end marker.
//! Price of Loyalty {2}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn. If mana from a Treasure was spent to cast this spell, that creature gets +2/+0 until
//! end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriceOfLoyalty
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::Paid(PaidAmount::ManaSpentFrom {
                        objects: Objects::This,
                        from: Subtype::Treasure,
                    }),
                    Comparison::MoreThan,
                    Amount::Fixed(0),
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
