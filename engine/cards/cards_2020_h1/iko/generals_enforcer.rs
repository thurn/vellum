// Generated from the card store by `just card header`: notes go below the end marker.
//! General's Enforcer {W}{B}
//! Creature — Human Soldier, 2/3
//!
//! Legendary Humans you control have indestructible.
//! {2}{W}{B}: Exile target card from a graveyard. If it was a creature card, create a 1/1 white
//! Human Soldier creature token.
// End of the generated card header.
// Provisional (unread 65903872fead, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: General's Enforcer
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::GeneralsEnforcer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
                Filter::Subtype(Subtype::Human),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::activated(Cost::mana(mana("{2}{W}{B}")))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&sequence(&[
                exile(target()),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::CREATURE)),
                    &create_tokens(you(), &HUMAN_SOLDIER, 1),
                ),
            ])),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
