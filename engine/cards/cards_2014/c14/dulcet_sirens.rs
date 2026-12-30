// Generated from the card store by `just card header`: notes go below the end marker.
//! Dulcet Sirens {2}{U}
//! Creature — Siren, 1/3
//!
//! {U}, {T}: Target creature attacks target opponent this turn if able.
//! Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MUST_ATTACK: RuleChange = RuleChange {
    players: Players::ThatPlayer,
    what: Governed::AttacksPlayerIfAble(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::DulcetSirens
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .targeting(&[TargetSpec::creature(), TargetSpec::opponent()])
            .effect(&for_each_player(
                nth_target_player(1),
                &change_rule(&MUST_ATTACK, Duration::EndOfTurn),
            ))],
    )
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIRENS: &str = Card::DulcetSirens;
    const BEARS: &str = Prop::GreenCreature;
    /// The third player.
    const OTHER: Player = Player(P2);

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the creature attacks the targeted opponent of two")
                .seats(3)
                .at(2, P1, TurnStep::BeginningOfCombat)
                .battlefield(P0, &[SIRENS, Card::Island])
                .battlefield(P1, &[BEARS])
                .actions(&[
                    ME.activates(SIRENS, 0),
                    ME.targets(BEARS),
                    ME.targets_player(OTHER),
                    advance_to(2, TurnStep::PostcombatMain),
                    ME.life(20),
                    OTHER.life(18),
                ]),
        ];
}
