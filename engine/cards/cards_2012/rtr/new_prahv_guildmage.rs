// Generated from the card store by `just card header`: notes go below the end marker.
//! New Prahv Guildmage {W}{U}
//! Creature — Human Wizard, 2/2
//!
//! {W}{U}: Target creature gains flying until end of turn.
//! {3}{W}{U}: Detain target nonland permanent an opponent controls. (Until your next turn, that
//! permanent can't attack or block and its activated abilities can't be activated.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Filter = Filter::All(&[
    Filter::Not(&Filter::Types(Types::LAND)),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::NewPrahvGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}{U}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{3}{W}{U}")))
            .target(&TargetSpec::permanent(THEIRS))
            .effect(&Effect::Keyword(&KeywordEffect::Designation(
                DesignationEffect::Detain(target()),
            ))),
    ])
    .card();
