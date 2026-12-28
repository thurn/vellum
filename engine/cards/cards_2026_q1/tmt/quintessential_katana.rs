// Generated from the card store by `just card header`: notes go below the end marker.
//! Quintessential Katana {W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has "Whenever this creature deals combat damage, untap it and
//! you gain 2 life."
//! Whenever a Ninja you control enters, you may attach this Equipment to it.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Ninja),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::QuintessentialKatana
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &attach(this(), that_card()))),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::And])
            .refers(&[(2, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .grants(&[Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE)
        .effect(&sequence(&[Effect::Untap(this()), gain_life(you(), 2)]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KATANA: &str = Card::QuintessentialKatana;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Quintessential Katana's holder untaps and you gain 2 life on damage")
                .battlefield(P0, &[KATANA, Prop::Vanilla, Card::Plains, Card::Plains])
                .actions(&[
                    ME.activates(KATANA, 2),
                    Resolve,
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    advance_to(1, TurnStep::CombatDamage),
                    Resolve,
                    THEM.life(17),
                    ME.life(22),
                    ME.tapped(Prop::Vanilla, 0),
                ]),
        ];
}
