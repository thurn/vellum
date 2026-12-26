// Generated from the card store by `just card header`: notes go below the end marker.
//! Hive of the Eye Tyrant
//! Land
//!
//! If you control two or more other lands, this land enters tapped.
//! {T}: Add {B}.
//! {3}{B}: Until end of turn, this land becomes a 3/3 black Beholder creature with menace and
//! "Whenever this creature attacks, exile target card from defending player's graveyard." It's
//! still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiveOfTheEyeTyrant
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::mana(mana("{3}{B}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::SetColors(Colors::BLACK),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Beholder),
                Modification::AddKeywords(Keywords::MENACE),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Owned(&Players::DefendingPlayer),
        ))
        .effect(&exile(target()))])
    .card();
