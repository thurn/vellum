// Generated from the card store by `just card header`: notes go below the end marker.
//! Silvanus's Invoker {2}{G}
//! Creature — Dragon Druid, 3/2
//!
//! Conjure Elemental — {8}: Untap target land you control. It becomes an 8/8 Elemental creature
//! with trample and haste until end of turn. It's still a land.
// End of the generated card header.
// Provisional (unread 46823b202451, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilvanussInvoker
    .abilities(&[Ability::activated(Cost::mana(mana("{8}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(8), &Amount::Fixed(8)),
                    Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Elemental),
                ],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Conjure Elemental")])
    .card();
