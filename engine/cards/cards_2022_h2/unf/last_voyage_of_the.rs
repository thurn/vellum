// Generated from the card store by `just card header`: notes go below the end marker.
//! Last Voyage of the _____ {3}{B}
//! Enchantment
//!
//! When this enchantment enters, you may put a name sticker on it, then it becomes an Aura with
//! enchant creature. Return a creature card from your graveyard to the battlefield and attach this
//! Aura to it.
//! Enchanted creature gets +2/+0 for each name sticker on this Aura with seven or fewer letters.
//! When this Aura leaves the battlefield, sacrifice enchanted creature.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SHORT_NAMES: Amount = Amount::NameStickers {
    on: Some(&this()),
    metric: NameMetric::AtMost(7),
};

pub static CARD: CardDef = Printed::LastVoyageOfThe
    .abilities(&[
        when_enters(&sequence(&[
            may_put_sticker_of(StickerKind::Name, this()),
            modify(
                this(),
                &[
                    Modification::SetSubtype(Subtype::Aura),
                    Modification::grant(0),
                ],
                Duration::Indefinite,
            ),
            Effect::Choice(ChoiceEffect::ReturnOneOf {
                player: you(),
                among: cards_in(Zone::Graveyard, &you(), creature()),
            }),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Times(2, &SHORT_NAMES),
                &Amount::Fixed(0),
            )],
        }),
        Ability::triggered(&Trigger::LEAVES).effect(&sacrifice(Objects::AttachedTo)),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::Then, Join::Stop, Join::And])
            .says_this_aura(),
        Wording::of(1).says_this_aura(),
        Wording::of(2).says_this_aura(),
    ])
    .card();
