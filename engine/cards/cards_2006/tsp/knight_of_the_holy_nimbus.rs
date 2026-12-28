// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of the Holy Nimbus {W}{W}
//! Creature — Human Rebel Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! If this creature would be destroyed, regenerate it. (Tap it, remove it from combat, and heal all
//! damage on it.)
//! {2}: This creature can't be regenerated this turn. Only your opponents may activate this
//! ability.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfTheHolyNimbus
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::flanking(),
        Ability::replacing(&Replacement::regenerates_if_destroyed()),
        Ability::activated(Cost::mana(mana("{2}")))
            .effect(&Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::Regenerate(this()),
                    when: When::Never,
                },
                duration: Duration::EndOfTurn,
            })
            .opponents_only(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An opponent's {2} keeps the Knight from regenerating")
                .interaction(&[Card::LightningBolt])
                .battlefield(P0, &[Card::KnightOfTheHolyNimbus])
                .battlefield(P1, &[Card::Mountain; 4])
                .hand(P1, &[Card::LightningBolt; 2])
                .actions(&[
                    THEM.casts(Card::LightningBolt),
                    THEM.targets(Card::KnightOfTheHolyNimbus),
                    Resolve,
                    ME.tapped(Card::KnightOfTheHolyNimbus, 1),
                    ME.passes(),
                    THEM.activates(Card::KnightOfTheHolyNimbus, 2),
                    Resolve,
                    ME.passes(),
                    THEM.casts(Card::LightningBolt),
                    THEM.targets(Card::KnightOfTheHolyNimbus),
                    // Nobody can respond, so the spell resolves at once.
                    ME.has(Zone::Graveyard, Card::KnightOfTheHolyNimbus, 1),
                ]),
        ];
}
