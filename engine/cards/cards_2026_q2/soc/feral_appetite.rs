// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Appetite {2}{G}
//! Enchantment
//!
//! Attacking Pests you control get +1/+0 and have deathtouch.
//! {1}{G}: Exile target card from a graveyard. If a creature card is exiled this way, create a 1/1
//! black and green Pest creature token with "When this token dies, you gain 1 life."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Feral Appetite
static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::FeralAppetite
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Attacking,
                Filter::Subtype(Subtype::Pest),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
        }),
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&sequence(&[
                exile(target()),
                if_then(
                    Condition::Compare(
                        Amount::Count(&Objects::Matching(
                            &Objects::Those,
                            Filter::Types(Types::CREATURE),
                        )),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    &create_tokens(you(), &PEST, 1),
                ),
            ])),
    ])
    .card()
    .creating(&[&PEST]);
