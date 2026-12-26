// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethereal Absolution {4}{W}{B}
//! Enchantment
//!
//! Creatures you control get +1/+1.
//! Creatures your opponents control get -1/-1.
//! {2}{W}{B}: Exile target card from an opponent's graveyard. If it was a creature card, you create
//! a 1/1 white and black Spirit creature token with flying.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ethereal Absolution
static SPIRIT: CardDef = Token::SpiritTokenWb.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::EtherealAbsolution
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
        Ability::activated(Cost::mana(mana("{2}{W}{B}")))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            ))
            .effect(&sequence(&[
                exile(target()),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::CREATURE)),
                    &create_tokens(you(), &SPIRIT, 1),
                ),
            ])),
    ])
    .wordings(&[Wording::of(2)
        .says_you_at(&[1])
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
