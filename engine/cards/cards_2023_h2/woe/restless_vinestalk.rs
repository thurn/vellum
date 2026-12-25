// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Vinestalk
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {U}.
//! {3}{G}{U}: Until end of turn, this land becomes a 5/5 green and blue Plant creature with
//! trample. It's still a land.
//! Whenever this land attacks, up to one other target creature has base power and toughness 3/3
//! until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestlessVinestalk
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{3}{G}{U}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                Modification::SetColors(Colors::GREEN.union(Colors::BLUE)),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Plant),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(3),
                    &Amount::Fixed(3),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
