// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Panther, Most Dangerous {2}{W}
//! Legendary Creature — Human Warrior Hero, 3/3
//!
//! Whenever Black Panther is dealt damage, he deals that much damage to any other target.
//! Power-up — {5}{W}{W}: Put two +1/+1 counters on Black Panther. Other creatures you control get
//! +2/+2 until end of turn. (Activate each power-up ability only once. Reduce the cost by his mana
//! cost if he entered this turn.)
// End of the generated card header.
// Provisional (unread 6741cce7d71b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BlackPantherMostDangerous
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
            .target(&TargetSpec::any_target().other())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
        Ability::activated(Cost::mana(mana("{5}{W}{W}")))
            .power_up()
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 2),
                modify(
                    Objects::Other(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
