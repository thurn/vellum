// Generated from the card store by `just card header`: notes go below the end marker.
//! Preston Garvey, Minuteman {2}{R}{G}{W}
//! Legendary Creature — Human Soldier, 4/4
//!
//! At the beginning of combat on your turn, create a green Aura enchantment token named Settlement
//! attached to up to one target land you control. It has enchant land and "Enchanted land has '{T}:
//! Add one mana of any color.'"
//! Whenever Preston Garvey attacks, untap each enchanted permanent you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

static SETTLEMENT: CardDef = Token::Settlement
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

pub static CARD: CardDef = Printed::PrestonGarveyMinuteman
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), yours()]),
            ))
            .effect(&Effect::Keyword(&KeywordEffect::CreateAttached {
                player: Players::You,
                token: &SETTLEMENT,
                to: target(),
            })),
        whenever_attacks(&Effect::Untap(permanents(Filter::All(&[
            Filter::Enchanted { ours: false },
            yours(),
        ])))),
    ])
    .wordings(&[Wording::of(1).says_each()])
    .card()
    .creating(&[&SETTLEMENT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRESTON: &str = Card::PrestonGarveyMinuteman;
    const SETTLED: &str = "Settlement";
    const BOLT: &str = Card::LightningBolt;

    const SETUP: Scenario = Scenario::setup()
        .interaction(&[BOLT])
        .hand(P0, &[BOLT])
        .permanents(
            P0,
            &[
                Permanent::new(PRESTON),
                Permanent::new(Card::Mountain),
                Permanent::new(Card::Island).tapped(),
            ],
        );

    pub const SCENARIOS: &[Scenario] = &[SETUP
        .titled("Preston settles a land, and his attack untaps only that land")
        .actions(&[
            ME.passes(),
            ME.target_count(1),
            ME.targets(Card::Mountain),
            Resolve,
            ME.controls(SETTLED, 1),
            ME.has_subtype(SETTLED, Subtype::Aura, true),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.tapped(Card::Mountain, 1),
            ME.passes(),
            ME.attacks_with(PRESTON),
            Resolve,
            ME.tapped(Card::Mountain, 0),
            ME.tapped(Card::Island, 1),
        ])];
}
