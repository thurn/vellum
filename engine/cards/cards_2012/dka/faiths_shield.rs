// Generated from the card store by `just card header`: notes go below the end marker.
//! Faith's Shield {W}
//! Instant
//!
//! Target permanent you control gains protection from the color of your choice until end of turn.
//! Fateful hour — If you have 5 or less life, instead you and each permanent you control gain
//! protection from the color of your choice until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Gains protection from the color of your choice". The player's part of the second sentence
/// chooses the color, and each permanent's part uses the same one.
const PROTECTION: &[Modification] = &[Modification::AddProtection(Protection::ChosenColor)];

pub static CARD: CardDef = Printed::FaithsShield
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Whose(&Players::You)))
        .effect(&if_else(
            Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtMost,
                Amount::Fixed(5),
            ),
            &sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::PlayerProtection(Protection::ChosenColor),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
                modify(
                    permanents(Filter::Whose(&Players::You)),
                    PROTECTION,
                    Duration::EndOfTurn,
                ),
            ]),
            &modify(target(), PROTECTION, Duration::EndOfTurn),
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Fateful hour")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIELD: &str = Card::FaithsShield;
    const RIFT: &str = Card::FlameRift;

    /// P0 at `life`, with a Plains to target and the mana for both spells. Flame Rift, a red
    /// sorcery, deals 4 damage to each player.
    const fn at_life(name: &'static str, life: i16) -> Scenario {
        Scenario::new(name)
            .interaction(&[RIFT])
            .life(P0, life)
            .battlefield(P0, &[Card::Plains, Card::Mountain, Card::Mountain])
            .hand(P0, &[SHIELD, RIFT])
    }

    pub const SCENARIOS: &[Scenario] = &[
        at_life("at 5 life you gain protection from the color too", 5).actions(&[
            ME.casts(SHIELD),
            ME.targets(Card::Plains),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.casts(RIFT),
            Resolve,
            ME.life(5),
            THEM.life(16),
        ]),
        at_life("at 6 life only the target gains protection", 6).actions(&[
            ME.casts(SHIELD),
            ME.targets(Card::Plains),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.casts(RIFT),
            Resolve,
            ME.life(2),
            THEM.life(16),
        ]),
    ];
}
