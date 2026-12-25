// Generated from the card store by `just card header`: notes go below the end marker.
//! Wakeroot Elemental {4}{G}{G}
//! Creature — Elemental, 5/5
//!
//! {G}{G}{G}{G}{G}: Untap target land you control. It becomes a 5/5 Elemental creature with haste.
//! It's still a land. (This effect lasts as long as that land remains on the battlefield.)
// End of the generated card header.
// Provisional (unread 162a9734be86, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakerootElemental
    .abilities(&[Ability::activated(Cost::mana(mana("{G}{G}{G}{G}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Elemental),
                ],
                Duration::Indefinite,
            ),
            modify(
                target(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::Indefinite,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
