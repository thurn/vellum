//! The tiles of the abilities a permanent gained or lost, a row from the lower left of its card.
//! MTG Arena puts a light blue tile there for each ability an effect gives (`VXnx3DA7NkQ`
//! 36:31.0, `SKdweFR8E9s` 1:09:33.0). A Vellum card prints its own keywords in full, so only the
//! abilities that differ from the print wear a tile, and one that was lost is grey and struck
//! through. Phasing wears one even when printed.

use glam::{Affine3A, Vec2};
use vellum_protocol::protocol::{MarkedAbility, ObjectView};

use super::{Badges, Draw, On, Plate, Sprite, faded, panel, quad, tags::Foot};
use kit_base::tokens::badge;
use kit_frame::frame::FrameBuilder;
use kit_ui::input::IconCell;
use kit_ui::widgets::icons::{AbilityIcon, LOCK_SIDE};

/// The icon on `ability`'s tile.
const fn icon(ability: MarkedAbility) -> AbilityIcon {
    match ability {
        MarkedAbility::Flying => AbilityIcon::Flying,
        MarkedAbility::Reach => AbilityIcon::Reach,
        MarkedAbility::FirstStrike => AbilityIcon::FirstStrike,
        MarkedAbility::DoubleStrike => AbilityIcon::DoubleStrike,
        MarkedAbility::Vigilance => AbilityIcon::Vigilance,
        MarkedAbility::Haste => AbilityIcon::Haste,
        MarkedAbility::Trample => AbilityIcon::Trample,
        MarkedAbility::Menace => AbilityIcon::Menace,
        MarkedAbility::Lifelink => AbilityIcon::Lifelink,
        MarkedAbility::Deathtouch => AbilityIcon::Deathtouch,
        MarkedAbility::Hexproof => AbilityIcon::Hexproof,
        MarkedAbility::Ward => AbilityIcon::Ward,
        MarkedAbility::Shroud => AbilityIcon::Shroud,
        MarkedAbility::Indestructible => AbilityIcon::Indestructible,
        MarkedAbility::Protection => AbilityIcon::Protection,
        MarkedAbility::Defender => AbilityIcon::Defender,
        MarkedAbility::CantAttack => AbilityIcon::CantAttack,
        MarkedAbility::CantBlock => AbilityIcon::CantBlock,
        MarkedAbility::Evasion => AbilityIcon::Evasion,
        MarkedAbility::Phasing => AbilityIcon::Phasing,
        MarkedAbility::Other => AbilityIcon::Other,
    }
}

/// Where the atlas holds each ability's icon, by [`AbilityIcon`].
#[derive(Debug, Default)]
pub(super) struct AbilitySprites([Option<Sprite>; AbilityIcon::ALL.len()]);

impl AbilitySprites {
    /// Records where the icons are in an atlas page that is ready.
    pub fn add(&mut self, page: u16, cells: &[IconCell]) {
        for (ability, sprite) in AbilityIcon::ALL.into_iter().zip(&mut self.0) {
            let cell = (cells.iter())
                .rfind(|c| c.icon == ability.id() && c.size == LOCK_SIDE && c.shadow == 0);
            if let Some(cell) = cell {
                *sprite = Some(Sprite {
                    page,
                    rect: cell.rect,
                });
            }
        }
    }

    /// Where the icon of `ability` is, once its sprite has arrived.
    pub fn of(&self, ability: MarkedAbility) -> Option<Sprite> {
        self.get(icon(ability))
    }

    fn get(&self, ability: AbilityIcon) -> Option<Sprite> {
        self.0[ability as usize]
    }
}

impl Badges {
    /// Writes a tile onto `card` for each ability `object` gained or lost, from `foot` on, in
    /// rows above the plaque when the foot has no room left. A tile takes its records from the
    /// card's `left` budget, then from the frame's shared text pool, and is left out when
    /// neither has room. Nothing is written before the icons' sprites arrive.
    pub(super) fn write_abilities(
        &self,
        object: &ObjectView,
        foot: &mut Foot,
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        let tuning = self.tuning().ability;
        let em = self.em();
        let size = Vec2::splat(tuning.size * em);
        let raise = self.raise(&on.pose);
        for change in &object.ability_changes {
            let Some(glyph) = self.abilities.of(change.ability) else {
                continue;
            };
            let stroke = (change.lost)
                .then(|| self.abilities.get(AbilityIcon::Lost))
                .flatten();
            let records = 2 + usize::from(stroke.is_some());
            let from_card = records.min(*left);
            if records > from_card && !builder.take_text_room(records - from_card) {
                return;
            }
            *left -= from_card;
            let at = self.foot_place(size, tuning.gap * em, foot) + Vec2::X * (size.x / 2.0);
            let plate = Plate {
                at,
                size,
                radius: tuning.radius * em,
                border: tuning.border * em,
                fill: if change.lost {
                    badge::ABILITY_LOST
                } else {
                    badge::ABILITY
                },
                edge: badge::ABILITY_BORDER,
                numerals: 0.0,
            };
            panel(&plate, (card, on, raise), builder);
            let mut draw = |sprite, ink| {
                let face = quad(card, at, Vec2::splat(tuning.icon * em), 2.0 * raise);
                builder.draw_over(on.band, Draw::icon(face, faded(ink, on.opacity), sprite));
            };
            draw(glyph, badge::ABILITY_INK);
            if let Some(stroke) = stroke {
                draw(stroke, badge::ABILITY_LOST_STROKE);
            }
        }
    }
}
