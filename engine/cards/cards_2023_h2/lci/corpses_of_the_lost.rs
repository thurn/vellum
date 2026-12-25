// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpses of the Lost {2}{B}
//! Enchantment
//!
//! Skeletons you control get +1/+0 and have haste.
//! When this enchantment enters, create a 2/2 black Skeleton Pirate creature token.
//! At the beginning of your end step, if you descended this turn, you may pay 1 life. If you do,
//! return this enchantment to its owner's hand. (You descended if a permanent card was put into
//! your graveyard from anywhere.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Corpses of the Lost
static SKELETON_PIRATE: CardDef = Token::SkeletonPirateToken.card();

pub static CARD: CardDef = Printed::CorpsesOfTheLost
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Skeleton),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        when_enters(&create_tokens(you(), &SKELETON_PIRATE, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::Descended, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(1)])),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .card()
    .creating(&[&SKELETON_PIRATE]);
