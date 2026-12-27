//! 将軍の登用・委任画面と、戦場から届く伝令。

use super::*;
use crate::lang::tx;

const PAGE_SIZE: usize = 7;
const GOLD: [f32; 4] = [1.0, 0.86, 0.52, 1.0];
const TEXT: [f32; 4] = [0.94, 0.92, 0.86, 1.0];
const DIM: [f32; 4] = [0.73, 0.75, 0.77, 1.0];

#[derive(Default)]
pub(super) struct GeneralPanel {
    pub(super) roster: bool,
    pub(super) page: usize,
    pub(super) selected: Option<usize>,
}

impl Game {
    pub(super) fn open_generals(&mut self) {
        let opening = !self.show_generals;
        self.do_act(Act::CloseOverlay);
        self.show_generals = opening;
        if opening {
            self.mode = Mode::Normal;
            let player = self.world.player;
            let owned = self
                .sel_b
                .iter()
                .filter_map(|&h| self.world.bld(h))
                .filter(|b| b.nation as usize == player)
                .find_map(|b| self.world.production_general(b))
                .or_else(|| self.world.generals.iter().position(|g| g.nation as usize == player));
            self.general_panel = GeneralPanel {
                roster: owned.is_none(),
                selected: owned,
                page: 0,
            };
        }
    }

    pub(super) fn render_generals(&mut self) {
        let (w, h) = (self.gfx.width as f32, self.gfx.height as f32);
        let pw = (w - 24.0).min(920.0);
        let ph = (h - 20.0).min(550.0);
        let (x, y) = ((w - pw) * 0.5, (h - ph) * 0.5);
        let right = x + pw;
        let bottom = y + ph;
        let player = self.world.player;
        let owned = self
            .world
            .generals
            .iter()
            .filter(|g| g.nation as usize == player)
            .count();
        let candidates = if self.general_panel.roster {
            let mut ids: Vec<_> = (0..GENERALS.len()).collect();
            ids.sort_by_key(|&id| {
                let owner = self.world.generals[id].nation;
                (owner != NONE, GENERALS[id].cost(player)[0] as u32)
            });
            ids
        } else {
            (0..GENERALS.len())
                .filter(|&id| self.world.generals[id].nation as usize == player)
                .collect()
        };
        let pages = candidates.len().div_ceil(PAGE_SIZE).max(1);
        let page = self.general_panel.page.min(pages - 1);
        self.general_panel.page = page;
        let entries: Vec<_> = candidates.into_iter().skip(page * PAGE_SIZE).take(PAGE_SIZE).collect();
        let selected = self
            .general_panel
            .selected
            .filter(|id| entries.contains(id))
            .or_else(|| entries.first().copied());
        self.general_panel.selected = selected;

        self.gfx.fill_rect(0.0, 0.0, w, h, [0.0, 0.0, 0.0, 0.55]);
        self.art.draw_stone_panel(&self.gfx, x, y, right, bottom);
        self.art
            .draw_corner_ornaments(&self.gfx, x + 3.0, y + 3.0, right - 3.0, bottom - 3.0, 16.0);
        self.gfx.text_shadow(
            t!("将軍", "Generals", "将领"),
            x + 22.0,
            y + 12.0,
            160.0,
            32.0,
            Font::Big,
            GOLD,
        );
        self.add_button(
            right - 108.0,
            y + 13.0,
            right - 16.0,
            y + 49.0,
            t!("閉じる", "Close", "关闭"),
            "",
            0,
            true,
            Act::CloseOverlay,
            "",
        );

        let left = x + 16.0;
        let split = x + (pw * 0.43).min(370.0);
        let lw = split - left - 10.0;
        let mid = left + lw * 0.5;
        let roster = self.general_panel.roster;
        let mine = tf!(
            "自国の将軍 {}/{}",
            "My generals {}/{}",
            "我国将领 {}/{}",
            owned,
            GENERAL_LIMIT
        );
        self.add_button(
            left,
            y + 57.0,
            mid - 2.0,
            y + 97.0,
            &mine,
            "",
            0,
            true,
            Act::GeneralTab(false),
            "",
        );
        self.add_button(
            mid + 2.0,
            y + 57.0,
            left + lw,
            y + 97.0,
            t!("登用名簿", "Recruitment", "登用名册"),
            "",
            0,
            true,
            Act::GeneralTab(true),
            "",
        );
        let (tab_left, tab_right) = if roster {
            (mid + 2.0, left + lw)
        } else {
            (left, mid - 2.0)
        };
        self.gfx
            .stroke_round(tab_left, y + 57.0, tab_right, y + 97.0, 4.0, 1.5, GOLD);

        let list_top = y + 106.0;
        let list_bottom = bottom - 53.0;
        let row = ((list_bottom - list_top) / PAGE_SIZE as f32).min(55.0);
        self.art
            .draw_inset_box(&self.gfx, left, list_top, left + lw, list_bottom);
        for (i, id) in entries.into_iter().enumerate() {
            let top = list_top + i as f32 * row;
            let def = &GENERALS[id];
            let general = self.world.generals[id];
            let name = tx(def.name);
            let status = match general.nation {
                NONE => def.doctrine.name().to_string(),
                n if n as usize == player => {
                    let troops = self.world.general_troops(id).len();
                    let facilities = self.world.general_facilities(id);
                    if troops == 0 && facilities == 0 {
                        t!("副官", "Adjutant", "副官").to_string()
                    } else {
                        tf!(
                            "指揮下 {}体・{}施設",
                            "{} units · {} facilities",
                            "麾下 {}个单位 · {}座设施",
                            troops,
                            facilities
                        )
                    }
                }
                n => tf!(
                    "{}に所属",
                    "Serving {}",
                    "效力于{}",
                    tx(self.world.nations[n as usize].name)
                ),
            };
            if selected == Some(id) {
                self.gfx.fill_round(
                    left + 2.0,
                    top + 2.0,
                    left + lw - 2.0,
                    top + row - 1.0,
                    4.0,
                    [0.20, 0.30, 0.36, 0.96],
                );
                self.gfx
                    .stroke_round(left + 2.0, top + 2.0, left + lw - 2.0, top + row - 1.0, 4.0, 1.1, GOLD);
            }
            let size = (row - 6.0).min(47.0);
            if let Some(art) = self.art.general_portrait(id) {
                self.gfx
                    .draw_bitmap(art, left + 4.0, top + 3.0, left + 4.0 + size, top + 3.0 + size);
            }
            let text_x = left + 10.0 + size;
            self.gfx
                .text(name, text_x, top + 3.0, lw - size - 16.0, 22.0, Font::Normal, TEXT);
            self.gfx
                .text(&status, text_x, top + 23.0, lw - size - 16.0, 19.0, Font::Small, DIM);
            self.buttons.push(Button {
                x0: left,
                y0: top,
                x1: left + lw,
                y1: top + row,
                label: String::new(),
                key: 0,
                enabled: true,
                act: Act::GeneralSelect(id),
                tip: name.to_string(),
            });
        }
        if roster && pages > 1 {
            self.add_button(
                left,
                bottom - 47.0,
                left + 65.0,
                bottom - 12.0,
                "◀",
                "",
                0,
                page > 0,
                Act::GeneralPage(-1),
                t!("前の頁", "Previous page", "上一页"),
            );
            self.add_button(
                left + lw - 65.0,
                bottom - 47.0,
                left + lw,
                bottom - 12.0,
                "▶",
                "",
                0,
                page + 1 < pages,
                Act::GeneralPage(1),
                t!("次の頁", "Next page", "下一页"),
            );
            self.gfx.text(
                &format!("{} / {}", page + 1, pages),
                left + 68.0,
                bottom - 43.0,
                lw - 136.0,
                30.0,
                Font::NormalCenter,
                TEXT,
            );
        }

        let (dx, dw) = (split + 13.0, right - split - 31.0);
        self.art
            .draw_inset_box(&self.gfx, split, y + 57.0, right - 16.0, bottom - 12.0);
        let Some(id) = selected else {
            self.gfx.text(
                t!(
                    "登用名簿から将軍を迎えると、兵営や港を割り当てられます。",
                    "Recruit a general to assign barracks or harbors.",
                    "登用将领后可分配兵营和港口。"
                ),
                dx,
                y + 76.0,
                dw,
                70.0,
                Font::Normal,
                TEXT,
            );
            return;
        };
        let def = &GENERALS[id];
        let general = self.world.generals[id];
        if let Some(art) = self.art.general_portrait(id) {
            self.gfx.draw_bitmap(art, dx, y + 66.0, dx + 100.0, y + 166.0);
        }
        self.gfx
            .text_shadow(tx(def.name), dx + 105.0, y + 69.0, dw - 105.0, 33.0, Font::Big, GOLD);
        self.gfx.text(
            tx(def.origin),
            dx + 105.0,
            y + 103.0,
            dw - 106.0,
            24.0,
            Font::Normal,
            DIM,
        );
        self.gfx.text(tx(def.bio), dx, y + 169.0, dw, 56.0, Font::Normal, TEXT);

        if let Some(icon) = self.art.doctrine_icon(def.doctrine) {
            self.gfx.draw_bitmap(icon, dx, y + 228.0, dx + 47.0, y + 275.0);
        }
        self.gfx.text(
            def.doctrine.name(),
            dx + 55.0,
            y + 226.0,
            dw - 56.0,
            23.0,
            Font::Normal,
            GOLD,
        );
        self.gfx.text(
            def.doctrine.detail(),
            dx + 55.0,
            y + 251.0,
            dw - 56.0,
            50.0,
            Font::Small,
            TEXT,
        );
        let favored = tf!(
            "得意兵種：{}（攻撃 +8%）",
            "Specialty: {} (+8% attack)",
            "擅长兵种：{}（攻击 +8%）",
            tx(udef(def.preferred).name)
        );
        self.gfx.text(&favored, dx, y + 307.0, dw, 23.0, Font::Small, DIM);

        let skill_y = y + 336.0;
        self.gfx
            .text(def.skill_name(), dx, skill_y, dw, 25.0, Font::Normal, GOLD);
        let duration = if def.effect == SkillEffect::Recover {
            String::new()
        } else {
            tf!("（{}秒）", " for {} s", "（{}秒）", SKILL_DURATION as u32)
        };
        let skill = format!("{}{}", def.skill_detail(), duration);
        self.gfx.text(&skill, dx, skill_y + 25.0, dw, 25.0, Font::Normal, TEXT);
        let (x0, x1, by) = (dx, right - 30.0, bottom - 57.0);
        if general.nation as usize == player {
            let count = self.world.general_troops(id).len();
            let facilities = self.world.general_facilities(id);
            let available = self
                .sel_b
                .iter()
                .filter(|&&h| self.world.general_facility_candidate(player, id, h))
                .count();
            let (active, wait) = general.skill_time(self.world.time);
            let status = if active > 0.0 {
                tf!(
                    "効果中・残り{}秒",
                    "Active for {} s",
                    "生效中，剩余{}秒",
                    active.ceil() as u32
                )
            } else if wait > 0.0 {
                tf!("再使用まで{}秒", "Ready in {} s", "距再次可用{}秒", wait.ceil() as u32)
            } else {
                t!("使用可能", "Ready", "可使用").to_string()
            };
            self.gfx.text(&status, dx, skill_y + 51.0, dw, 23.0, Font::Small, DIM);
            let gap = 5.0;
            let bw = (x1 - x0 - gap * 2.0) / 3.0;
            let actions = [
                (
                    t!("施設を割当", "Assign facilities", "分配设施"),
                    tf!("選択中 {}", "{} selected", "选中 {}", available),
                    Act::GeneralAssignFacilities(id),
                    available > 0,
                    t!(
                        "地図で自国の完成済み兵営・港を選ぶ。そこで生産した兵や船は完成時に将軍の指揮下に入る。",
                        "Select completed barracks or a harbor. Units join the general when production finishes.",
                        "选择已完工的己方兵营或港口。新生产的单位在完成时加入该将领。"
                    ),
                ),
                (
                    t!("指揮権返還", "Recall troops", "收回指挥权"),
                    String::new(),
                    Act::GeneralRecall(id),
                    count > 0 || facilities > 0,
                    t!(
                        "部隊を直轄に戻し、施設の割り当ても解除する。",
                        "Return all units to direct control and unassign the production facilities.",
                        "将部队收回直辖，并取消生产设施的分配。"
                    ),
                ),
                (
                    t!("スキル発動", "Use skill", "发动技能"),
                    String::new(),
                    Act::GeneralSkill(id),
                    self.world.can_use_general_skill(player, id),
                    t!(
                        "配下の部隊に固有スキルを使用。再使用は90秒後。",
                        "Use the signature skill on assigned troops. Recharges in 90 seconds.",
                        "对麾下部队施放固有技能，90秒后可再次使用。"
                    ),
                ),
            ];
            for (i, (label, sub, act, enabled, tip)) in actions.into_iter().enumerate() {
                let bx = x0 + i as f32 * (bw + gap);
                self.add_button(bx, by, bx + bw, by + 38.0, label, &sub, 0, enabled, act, tip);
            }
        } else if general.nation == NONE {
            let allowed = self.world.can_recruit_general(player, id);
            let cost = Self::cost_str(def.cost(player));
            self.add_button(
                x0,
                by,
                x1,
                by + 38.0,
                t!("登用", "Recruit", "登用"),
                &cost,
                0,
                allowed.is_ok(),
                Act::GeneralRecruit(id),
                allowed.err().unwrap_or(t!(
                    "将軍は副官として加わり、兵営や港を割り当てられる。",
                    "The general joins as an adjutant. Assign barracks or harbors to build a command.",
                    "将领以副官身份加入，可分配兵营或港口。"
                )),
            );
        } else {
            let label = tf!(
                "{}が登用済み",
                "Recruited by {}",
                "已由{}登用",
                tx(self.world.nations[general.nation as usize].name)
            );
            self.gfx.text(&label, x0, by + 8.0, dw, 30.0, Font::Normal, DIM);
        }
    }

    pub(super) fn render_general_labels(&mut self) {
        if self.zoom < 6.0 {
            return;
        }
        let mut first = [false; GENERALS.len()];
        let (w, h) = (self.gfx.width as f32, self.gfx.height as f32);
        for u in &self.world.units {
            let Some(id) = self.world.general_of(u) else { continue };
            if first[id] || !u.on_map() || (u.nation as usize != self.world.player && !self.seen(u.pos)) {
                continue;
            }
            let (x, y) = self.world_to_screen(u.pos);
            if x < 0.0 || x > w || y < 0.0 || y > h {
                continue;
            }
            first[id] = true;
            let name = tx(GENERALS[id].name);
            let bw = self.gfx.measure(name, Font::Small).clamp(56.0, 155.0) + 25.0;
            let left = x - bw * 0.5;
            let top = y - (self.zoom * 1.3).clamp(14.0, 34.0) - 20.0;
            self.gfx
                .fill_round(left, top, left + bw, top + 20.0, 4.0, [0.04, 0.07, 0.11, 0.94]);
            if let Some(icon) = self.art.doctrine_icon(GENERALS[id].doctrine) {
                self.gfx
                    .draw_bitmap(icon, left + 2.0, top + 2.0, left + 18.0, top + 18.0);
            }
            self.gfx
                .text(name, left + 21.0, top + 2.0, bw - 23.0, 18.0, Font::Small, GOLD);
        }
    }

    pub(super) fn visible_general_report(&self, id: usize) -> Option<(GeneralReport, bool)> {
        let state = self.world.generals.get(id)?;
        let report = state.report?;
        if self.world.time - report.time > 14.0 {
            return None;
        }
        let ours = state.nation as usize == self.world.player;
        if ours
            || self.world.at_war(self.world.player, state.nation as usize)
                && self.seen(report.pos)
                && self
                    .world
                    .units
                    .iter()
                    .any(|u| u.on_map() && self.world.general_of(u) == Some(id) && self.seen(u.pos))
        {
            Some((report, ours))
        } else {
            None
        }
    }

    pub(super) fn render_general_reports(&mut self) {
        let recent = |own| {
            (0..GENERALS.len())
                .filter_map(|id| {
                    self.visible_general_report(id)
                        .filter(|(_, ours)| *ours == own)
                        .map(|(r, _)| (id, r))
                })
                .max_by(|(_, a), (_, b)| {
                    (a.kind == ReportKind::Aid && own)
                        .cmp(&(b.kind == ReportKind::Aid && own))
                        .then(a.time.total_cmp(&b.time))
                })
        };
        let reports = [(true, recent(true)), (false, recent(false))];
        let x = self.gfx.width as f32 - 374.0;
        let mut y = self.gfx.height as f32 - BOT_H - 74.0;
        for (ours, entry) in reports {
            let Some((id, report)) = entry else { continue };
            if y < self.top_h() + 42.0 {
                break;
            }
            self.art.draw_inset_box(&self.gfx, x, y, x + 366.0, y + 66.0);
            if let Some(art) = self.art.general_portrait(id) {
                self.gfx.draw_bitmap(art, x + 4.0, y + 6.0, x + 56.0, y + 58.0);
            }
            let from = if ours {
                t!("伝令", "Dispatch", "军报")
            } else {
                t!("敵軍報告", "Enemy report", "敌军战报")
            };
            let who = format!("{} · {}", from, tx(GENERALS[id].name));
            self.gfx.text(
                &who,
                x + 59.0,
                y + 4.0,
                294.0,
                22.0,
                Font::Normal,
                if ours { GOLD } else { [1.0, 0.65, 0.56, 1.0] },
            );
            let line = if report.kind == ReportKind::Skill {
                GENERALS[id].skill_name()
            } else {
                report.kind.text()
            };
            self.gfx.text(line, x + 59.0, y + 28.0, 215.0, 33.0, Font::Small, TEXT);
            self.add_button(
                x + 273.0,
                y + 24.0,
                x + 359.0,
                y + 60.0,
                t!("現場へ", "Locate", "前往"),
                "",
                0,
                true,
                Act::GeneralLocate(id),
                "",
            );
            y -= 70.0;
        }
    }
}
