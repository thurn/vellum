// Generated from the card store by `just card header`: notes go below the end marker.
//! Blanka, Ferocious Friend {3}{R}{G}
//! Legendary Creature — Human Beast Warrior, 5/5
//!
//! Haste
//! Rolling Attack — Blanka, Ferocious Friend has trample as long as you've cast three or more
//! spells this turn.
//! Electric Thunder — Whenever Blanka becomes the target of a spell, he gets +2/+2 until end of
//! turn and deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlankaFerociousFriend
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::triggered(
            &const { Trigger::becomes_target_of_spell(vellum_card::Subject::This, &Filter::Any) },
        )
        .effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
        ])),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Rolling Attack"),
        FlavorWord::new(1, "Electric Thunder"),
    ])
    .card();
