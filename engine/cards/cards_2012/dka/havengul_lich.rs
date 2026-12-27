// Generated from the card store by `just card header`: notes go below the end marker.
//! Havengul Lich {3}{U}{B}
//! Creature — Zombie Wizard, 4/4
//!
//! {1}: You may cast target creature card in a graveyard this turn. When you cast it this turn,
//! this creature gains all activated abilities of that card until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This creature gains all activated abilities of that card until end of turn."
const ITS_ABILITIES: Modification = Modification::Lend(&Lent {
    from: LentFrom::Carried,
    which: Lends::Activated,
});

pub static CARD: CardDef = Printed::HavengulLich
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::graveyard_card(creature()))
            .effect(&sequence(&[
                permit_cast(
                    you(),
                    target(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.worded_this_turn(),
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::CASTS_IT_THIS_TURN).effect(&modify(
            this(),
            &[ITS_ABILITIES],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICH: &str = Card::HavengulLich;
    /// "{T}: This creature deals 1 damage to any target." It costs {2}{U}.
    const SORCERER: &str = Card::ProdigalSorcerer;

    const LANDS: &[&str] = &[LICH, Card::Island, Card::Island, Card::Island, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        // The ability resolves before the creature spell does, so the Lich deals damage while the
        // Sorcerer is still a spell.
        Scenario::new(
            "Havengul Lich has the abilities of a creature card it cast while it is a spell",
        )
        .interaction(&[SORCERER])
        .battlefield(P0, LANDS)
        .graveyard(P1, &[SORCERER])
        .actions(&[
            ME.activates(LICH, 0),
            Resolve,
            ME.casts(SORCERER),
            stack(2),
            Resolve,
            stack(1),
            ME.activates_lent(LICH, 0, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
            ME.tapped(LICH, 1),
            Resolve,
            ME.controls(SORCERER, 1),
        ]),
        Scenario::new("Havengul Lich gains the abilities of a creature spell that was countered")
            .interaction(&[SORCERER])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Card::Counterspell])
            .graveyard(P0, &[SORCERER])
            .actions(&[
                ME.activates(LICH, 0),
                Resolve,
                ME.casts(SORCERER),
                stack(2),
                THEM.casts(Card::Counterspell),
                // Nobody can respond after Counterspell, so the triggered ability resolves too.
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, SORCERER, 1),
                ME.activates_lent(LICH, 0, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
            ]),
    ];
}
