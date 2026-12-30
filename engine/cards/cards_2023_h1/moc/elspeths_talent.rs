// Generated from the card store by `just card header`: notes go below the end marker.
//! Elspeth's Talent {2}{W}{W}
//! Enchantment — Aura
//!
//! Enchant planeswalker
//! Enchanted planeswalker has "[+1]: Create three 1/1 white Soldier creature tokens."
//! Whenever you activate a loyalty ability of enchanted planeswalker, creatures you control get
//! +2/+2 and gain vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Act, Acts, Subject};

// Token printings as made by: Elspeth's Talent
static SOLDIER: CardDef = Token::SoldierToken.card();

/// "Whenever you activate a loyalty ability of enchanted planeswalker".
static LOYALTY: Trigger = Trigger::of(
    TriggerEvent::Acts(Acts::of(Act::ActivatesLoyalty)),
    Subject::A(Filter::OneOf(&Objects::AttachedTo)),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::ElspethsTalent
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::PLANESWALKER))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&LOYALTY).effect(&modify(
            permanents(creature_you_control()),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .grants(&[Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &SOLDIER, 3))])
    .card()
    .creating(&[&SOLDIER]);
