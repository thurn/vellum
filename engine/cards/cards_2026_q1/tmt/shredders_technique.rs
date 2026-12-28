// Generated from the card store by `just card header`: notes go below the end marker.
//! Shredder's Technique {2}{B}
//! Sorcery
//!
//! Sneak {B} (You may cast this spell for {B} if you also return an unblocked attacker you control
//! to hand during the declare blockers step.)
//! Destroy target creature or enchantment. If an enchantment was destroyed this way, you lose 2
//! life.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShreddersTechnique
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&if_else(
            Condition::Is(target(), Filter::Types(Types::ENCHANTMENT)),
            &sequence(&[
                destroy(target()),
                if_then(
                    Condition::Compare(
                        Amount::DestroyedThisWay,
                        Comparison::MoreThan,
                        Amount::Fixed(0),
                    ),
                    &lose_life(you(), 2),
                ),
            ]),
            &destroy(target()),
        ))])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{B}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TECHNIQUE: &str = Card::ShreddersTechnique;
    const HELIOD: &str = Card::HeliodGodOfTheSun;
    const CLERIC: &str = "Cleric Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Shredder's Technique destroys an enchantment token and you lose 2 life")
            .battlefield(P1, &[HELIOD])
            .permanents(P1, &[Permanent::token(CLERIC)])
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(P0, &[TECHNIQUE])
            .interaction(&[HELIOD])
            .actions(&[
                ME.casts(TECHNIQUE),
                ME.targets(CLERIC),
                Resolve,
                THEM.controls(CLERIC, 0),
                ME.life(18),
            ]),
        Scenario::new("Shredder's Technique costs no life when an enchantment is indestructible")
            .battlefield(P1, &[HELIOD])
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(P0, &[TECHNIQUE])
            .interaction(&[HELIOD])
            .actions(&[
                ME.casts(TECHNIQUE),
                Resolve,
                THEM.controls(HELIOD, 1),
                ME.life(20),
            ]),
        Scenario::new("Shredder's Technique costs no life for destroying a creature")
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(P0, &[TECHNIQUE])
            .actions(&[
                ME.casts(TECHNIQUE),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.life(20),
            ]),
    ];
}
