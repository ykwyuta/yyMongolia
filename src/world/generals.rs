//! 将軍の登用、部隊の委任、戦場の判断と固有スキル。

use super::*;

pub const GENERAL_LIMIT: usize = 3;
pub const SKILL_DURATION: f32 = 18.0;
pub const SKILL_RECHARGE: f32 = 90.0;
const REPORT_REPEAT: f32 = 24.0;
const GUARD_RADIUS: f32 = 15.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doctrine {
    Advance,
    Ambush,
    Guard,
    Raid,
}

impl Doctrine {
    pub fn icon(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Advance => t!("積極攻勢", "Offensive", "积极进攻"),
            Self::Ambush => t!("伏撃", "Ambush", "伏击"),
            Self::Guard => t!("拠点防衛", "Defense", "据点防御"),
            Self::Raid => t!("遊撃", "Raiding", "机动作战"),
        }
    }

    pub fn detail(self) -> &'static str {
        match self {
            Self::Advance => t!(
                "敵の城邑へ進み、近くに敵兵がいれば先に交戦する。",
                "Advance on enemy cities and engage nearby troops first.",
                "向敌方城邑推进，优先迎战附近敌兵。"
            ),
            Self::Ambush => t!(
                "近くの森や丘に陣取り、引きつけた敵を迎撃する。",
                "Use nearby woods and hills to intercept approaching enemies.",
                "在附近的林丘设伏，迎击接近的敌军。"
            ),
            Self::Guard => t!(
                "委任時に最寄りの自国城邑を守り、敵が離れると帰陣する。",
                "Defend the friendly city nearest at assignment and return when foes withdraw.",
                "守卫委任时最近的己方城邑，敌军撤离后归阵。"
            ),
            Self::Raid => t!(
                "手薄な敵城邑や近くの敵兵を狙い、損耗すると退く。",
                "Strike vulnerable cities and nearby enemies. Withdraw when weakened.",
                "突袭守备薄弱的城邑和附近敌兵，损耗较大时撤退。"
            ),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SkillEffect {
    Field,
    Siege,
    Armor,
    Speed,
    Recover,
}

pub struct GeneralDef {
    pub name: &'static str,
    pub origin: &'static str,
    pub bio: &'static str,
    pub homeland: usize,
    pub preferred: u8,
    pub doctrine: Doctrine,
    pub effect: SkillEffect,
    pub percent: u8,
    skill: (&'static str, &'static str, &'static str),
}

impl GeneralDef {
    pub fn skill_name(&self) -> &'static str {
        t!(self.skill.0, self.skill.1, self.skill.2)
    }

    pub fn skill_detail(&self) -> String {
        let p = self.percent;
        match self.effect {
            SkillEffect::Field => tf!("対部隊ダメージ +{}%", "Damage to units +{}%", "对部队伤害 +{}%", p),
            SkillEffect::Siege => tf!("対建物ダメージ +{}%", "Damage to buildings +{}%", "对建筑伤害 +{}%", p),
            SkillEffect::Armor => tf!("受けるダメージ −{}%", "Incoming damage −{}%", "受到伤害 −{}%", p),
            SkillEffect::Speed => tf!("移動速度 +{}%", "Movement speed +{}%", "移动速度 +{}%", p),
            SkillEffect::Recover => tf!(
                "兵力を即座に最大値の{}%回復",
                "Restore {}% of maximum HP immediately",
                "立即恢复最大兵力的 {}%",
                p
            ),
        }
    }

    pub fn cost(&self, nation: usize) -> [f32; 3] {
        if nation == self.homeland || (nation == SONG && self.homeland == SOUTHERN_SONG) {
            [120.0, 0.0, 50.0]
        } else {
            [220.0, 0.0, 100.0]
        }
    }

    fn favors(&self, u: &Unit) -> bool {
        if self.preferred == UT_HORSE_ARCHER {
            u.kind == UnitKind::Cavalry && u.def().range > 1.5
        } else {
            u.kind == udef(self.preferred).class
        }
    }
}

#[path = "general_roster.rs"]
mod roster;
pub use roster::GENERALS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportKind {
    Advance,
    Hold,
    Engage,
    Withdraw,
    Aid,
    Skill,
}

impl ReportKind {
    pub fn text(self) -> &'static str {
        match self {
            Self::Advance => t!(
                "敵の城邑へ進軍します。",
                "We are advancing on an enemy city.",
                "我军正向敌方城邑进军。"
            ),
            Self::Hold => t!(
                "ここで陣を構え、敵を待ちます。",
                "We are holding position.",
                "我军在此列阵待敌。"
            ),
            Self::Engage => t!(
                "敵部隊と交戦中です。",
                "We have engaged enemy troops.",
                "我军正在与敌交战。"
            ),
            Self::Withdraw => t!(
                "損耗のため、友軍の城邑へ退きます。",
                "We are falling back to a friendly city.",
                "部队受损，正退往己方城邑。"
            ),
            Self::Aid => t!(
                "部隊が苦戦しています。援軍を！",
                "We are hard pressed. Send reinforcements!",
                "部队陷入苦战，请派援军！"
            ),
            Self::Skill => t!(
                "固有スキルを発動しました。",
                "Our signature skill is in effect.",
                "已发动固有技能。"
            ),
        }
    }
}

#[derive(Clone, Copy)]
pub struct GeneralReport {
    pub kind: ReportKind,
    pub pos: V2,
    pub time: f32,
}

#[derive(Clone, Copy)]
pub struct GeneralState {
    pub nation: u8,
    pub(super) post: V2,
    pub(super) active_until: f32,
    pub(super) ready_at: f32,
    pub report: Option<GeneralReport>,
    pub(super) last_order: Option<GeneralReport>,
}

impl GeneralState {
    pub const VACANT: Self = Self {
        nation: NONE,
        post: v2(0.0, 0.0),
        active_until: 0.0,
        ready_at: 0.0,
        report: None,
        last_order: None,
    };

    pub fn skill_time(self, now: f32) -> (f32, f32) {
        ((self.active_until - now).max(0.0), (self.ready_at - now).max(0.0))
    }
}

impl World {
    pub fn general_of(&self, u: &Unit) -> Option<usize> {
        let id = u.general as usize;
        self.generals
            .get(id)
            .filter(|g| g.nation == u.nation && self.nations[u.nation as usize].alive)
            .map(|_| id)
    }

    pub(super) fn release_generals(&mut self, n: usize) {
        for general in self.generals.iter_mut().filter(|g| g.nation as usize == n) {
            *general = GeneralState::VACANT;
        }
    }

    pub fn can_recruit_general(&self, n: usize, id: usize) -> Result<(), &'static str> {
        let Some(def) = GENERALS.get(id) else {
            return Err(t!("将軍が見つかりません", "General unavailable", "将领不可用"));
        };
        let Some(nation) = self.nations.get(n).filter(|nation| nation.alive && n < NATIONS.len()) else {
            return Err(t!(
                "登用できる国がありません",
                "No state available to recruit",
                "该国无法登用将领"
            ));
        };
        if self.generals[id].nation != NONE {
            return Err(t!("すでに登用されています", "Already recruited", "已被登用"));
        }
        if self.generals.iter().filter(|g| g.nation as usize == n).count() >= GENERAL_LIMIT {
            return Err(t!(
                "将軍は一国に3名までです",
                "Each state can recruit up to three generals",
                "每国最多登用三名将领"
            ));
        }
        if nation.res.iter().zip(def.cost(n)).any(|(&have, cost)| have < cost) {
            return Err(t!("資源が足りません", "Not enough resources", "资源不足"));
        }
        Ok(())
    }

    pub fn recruit_general(&mut self, n: usize, id: usize) -> Result<(), &'static str> {
        self.can_recruit_general(n, id)?;
        self.try_pay(n, GENERALS[id].cost(n));
        self.generals[id] = GeneralState {
            nation: n as u8,
            ..GeneralState::VACANT
        };
        Ok(())
    }

    pub fn general_troops(&self, id: usize) -> Vec<Handle> {
        (0..self.units.len())
            .filter(|&i| self.units[i].alive && self.general_of(&self.units[i]) == Some(id))
            .map(|i| self.uh(i))
            .collect()
    }

    pub fn production_general(&self, b: &Building) -> Option<usize> {
        let id = b.general as usize;
        self.generals.get(id).filter(|g| g.nation == b.nation).map(|_| id)
    }

    pub fn general_facility_candidate(&self, n: usize, id: usize, h: Handle) -> bool {
        self.bld(h).is_some_and(|b| {
            b.nation as usize == n
                && b.done()
                && matches!(b.kind, BKind::Barracks | BKind::Port)
                && b.general as usize != id
        })
    }

    pub fn general_facilities(&self, id: usize) -> usize {
        self.blds
            .iter()
            .filter(|b| b.alive && self.production_general(b) == Some(id))
            .count()
    }

    pub fn assign_general_facilities(&mut self, n: usize, id: usize, hs: &[Handle]) -> usize {
        if self.generals.get(id).is_none_or(|g| g.nation as usize != n) {
            return 0;
        }
        let mut assigned = 0;
        for &h in hs {
            if self.general_facility_candidate(n, id, h) {
                self.bld_mut(h).unwrap().general = id as u8;
                assigned += 1;
            }
        }
        assigned
    }

    pub(super) fn assign_produced_unit(&mut self, facility: Handle, troop: Handle) -> bool {
        let Some(id) = self.bld(facility).and_then(|b| self.production_general(b)) else {
            return false;
        };
        let Some(unit) = self
            .unit(troop)
            .filter(|u| u.kind.military() && u.nation == self.generals[id].nation)
        else {
            return false;
        };
        if !unit.kind.naval() && self.generals[id].post == v2(0.0, 0.0) {
            self.generals[id].post = self.general_home(unit.nation as usize, unit.pos);
        }
        self.unit_mut(troop).unwrap().general = id as u8;
        true
    }

    pub fn recall_general(&mut self, n: usize, id: usize) -> bool {
        if self.generals.get(id).is_none_or(|g| g.nation as usize != n) {
            return false;
        }
        for h in self.general_troops(id) {
            let u = self.unit_mut(h).unwrap();
            u.general = NONE;
            if !matches!(u.order, Order::Shuttle(..) | Order::Ferry(..)) {
                Self::clear_general_order(u);
            }
        }
        for facility in self.blds.iter_mut().filter(|b| b.alive && b.general as usize == id) {
            facility.general = NONE;
        }
        self.generals[id].post = v2(0.0, 0.0);
        self.generals[id].report = None;
        self.generals[id].last_order = None;
        true
    }

    fn clear_general_order(u: &mut Unit) {
        u.order = Order::Idle;
        u.resume = None;
        u.build_queue.clear();
        u.reset_nav();
    }

    fn general_home(&self, n: usize, pos: V2) -> V2 {
        self.blds
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                b.alive && b.done() && b.kind.city() && b.nation as usize == n && self.same_land(pos, b.center())
            })
            .min_by(|(_, a), (_, b)| a.center().dist(pos).total_cmp(&b.center().dist(pos)))
            .map_or(pos, |(i, _)| self.bld_approach_point(self.bh(i), pos))
    }

    pub fn can_use_general_skill(&self, n: usize, id: usize) -> bool {
        self.generals
            .get(id)
            .is_some_and(|g| g.nation as usize == n && g.ready_at <= self.time)
            && self.units.iter().any(|u| u.on_map() && self.general_of(u) == Some(id))
    }

    pub fn use_general_skill(&mut self, n: usize, id: usize) -> bool {
        if !self.can_use_general_skill(n, id) {
            return false;
        }
        let def = &GENERALS[id];
        let general = &mut self.generals[id];
        general.ready_at = self.time + SKILL_RECHARGE;
        if def.effect != SkillEffect::Recover {
            general.active_until = self.time + SKILL_DURATION;
        }
        let mut pos = None;
        for h in self.general_troops(id) {
            let u = self.unit_mut(h).unwrap();
            if u.on_map() {
                pos.get_or_insert(u.pos);
                if def.effect == SkillEffect::Recover {
                    u.hp = (u.hp + u.max_hp() * f32::from(def.percent) * 0.01).min(u.max_hp());
                }
            }
        }
        self.generals[id].report = pos.map(|pos| GeneralReport {
            kind: ReportKind::Skill,
            pos,
            time: self.time,
        });
        true
    }

    pub(super) fn general_skill(&self, u: &Unit, effect: SkillEffect) -> f32 {
        let Some(id) = self.general_of(u) else { return 0.0 };
        let def = &GENERALS[id];
        if def.effect == effect && self.generals[id].active_until > self.time {
            f32::from(def.percent) * 0.01
        } else {
            0.0
        }
    }

    pub(super) fn general_training(&self, u: &Unit) -> f32 {
        self.general_of(u)
            .filter(|&id| GENERALS[id].favors(u))
            .map_or(1.0, |_| 1.08)
    }

    pub(super) fn general_protects_city(&self, bi: usize) -> bool {
        let b = &self.blds[bi];
        self.tengri_resistance
            && self.units.iter().any(|u| {
                u.on_map()
                    && u.nation == b.nation
                    && u.pos.dist(b.center()) <= GUARD_RADIUS
                    && self.general_of(u).is_some()
            })
    }

    pub fn ai_assign_general(&mut self, n: usize) {
        if !self.war[n].iter().any(|&war| war) {
            return;
        }
        let existing = self.generals.iter().position(|g| g.nation as usize == n);
        if existing.is_some_and(|id| self.general_facilities(id) > 0) {
            return;
        }
        let Some(facility) = self
            .blds
            .iter()
            .enumerate()
            .find(|(_, b)| {
                b.alive && b.done() && b.nation as usize == n && matches!(b.kind, BKind::Barracks | BKind::Port)
            })
            .map(|(i, _)| self.bh(i))
        else {
            return;
        };
        let Some(id) = existing.or_else(|| {
            (0..GENERALS.len()).find(|&id| {
                (GENERALS[id].homeland == n || (n == SONG && GENERALS[id].homeland == SOUTHERN_SONG))
                    && self.can_recruit_general(n, id).is_ok()
            })
        }) else {
            return;
        };
        if existing.is_some() || self.recruit_general(n, id).is_ok() {
            self.assign_general_facilities(n, id, &[facility]);
        }
    }

    pub(super) fn update_generals(&mut self) {
        if self.time < self.generals_next {
            return;
        }
        self.generals_next = self.time + 2.5;
        let mut commands: [Vec<Handle>; GENERALS.len()] = std::array::from_fn(|_| Vec::new());
        let mut fleets: [Vec<Handle>; GENERALS.len()] = std::array::from_fn(|_| Vec::new());
        for (i, u) in self.units.iter().enumerate().filter(|(_, u)| u.alive) {
            if let Some(id) = self.general_of(u) {
                if u.kind.naval() {
                    fleets[id].push(self.uh(i));
                } else if u.aboard.is_none() {
                    commands[id].push(self.uh(i));
                }
            }
        }
        for (id, (troops, ships)) in commands.iter().zip(&fleets).enumerate() {
            let n = self.generals[id].nation as usize;
            if n >= NATIONS.len() {
                continue;
            }
            if troops.is_empty() && ships.is_empty() {
                self.generals[id].last_order = None;
                self.generals[id].report = None;
            }
            self.command_general(n, id, troops);
            self.command_general_fleet(n, id, ships, troops.is_empty());
        }
    }

    fn command_general_fleet(&mut self, n: usize, id: usize, ships: &[Handle], report: bool) {
        let mut dispatch = None;
        for &h in ships {
            let Some(ship) = self.unit(h) else { continue };
            if matches!(ship.order, Order::Shuttle(..) | Order::Unload(_)) || !ship.cargo.is_empty() {
                continue;
            }
            let pos = ship.pos;
            let doctrine = GENERALS[id].doctrine;
            let weak = ship.hp < ship.max_hp() * 0.55;
            let port = self
                .blds
                .iter()
                .enumerate()
                .filter(|(_, b)| b.alive && b.done() && b.nation as usize == n && b.kind == BKind::Port)
                .min_by(|(_, a), (_, b)| a.center().dist(pos).total_cmp(&b.center().dist(pos)))
                .and_then(|(i, b)| {
                    self.landing_for(pos, b.center())
                        .or_else(|| self.spawn_point(self.bh(i)).filter(|p| p.dist(pos) < 8.0))
                });
            let home = port.unwrap_or(pos);
            let enemy = self
                .nearest_enemy_unit(n, pos, ship.kind.sight())
                .filter(|&i| self.units[i].kind.naval() || self.units[i].pos.dist(pos) <= ship.def().range)
                .filter(|&i| doctrine != Doctrine::Guard || self.units[i].pos.dist(home) <= GUARD_RADIUS);
            let withdrawal = doctrine == Doctrine::Raid && weak && port.is_some();
            let attack = if withdrawal {
                None
            } else if let Some(i) = enemy {
                Some((
                    Target::Unit(self.uh(i)),
                    if weak { ReportKind::Aid } else { ReportKind::Engage },
                ))
            } else if matches!(doctrine, Doctrine::Advance | Doctrine::Raid) {
                self.blds
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| {
                        b.alive && b.kind.city() && b.center().dist(pos) < 90.0 && self.at_war(n, b.nation as usize)
                    })
                    .filter_map(|(i, b)| {
                        self.landing_for(pos, b.center())
                            .filter(|p| p.dist(b.center()) <= ship.def().range + 1.0)
                            .map(|_| {
                                (
                                    i,
                                    pos.dist(b.center()) + if doctrine == Doctrine::Raid { b.hp * 0.02 } else { 0.0 },
                                )
                            })
                    })
                    .min_by(|(_, a), (_, b)| a.total_cmp(b))
                    .map(|(i, _)| (Target::Bld(self.bh(i)), ReportKind::Advance))
            } else {
                None
            };
            let order = if let Some((target, kind)) = attack {
                if ship.order != Order::Attack(target) {
                    self.attack_units(&[h], target);
                }
                kind
            } else {
                if pos.dist(home) > 2.0 && !matches!(ship.order, Order::Move(goal) if goal.dist(home) < 2.0) {
                    self.move_units(&[h], home, false);
                }
                if withdrawal {
                    ReportKind::Withdraw
                } else {
                    ReportKind::Hold
                }
            };
            if enemy.is_some()
                && (n != self.player || self.ai_player)
                && (GENERALS[id].effect != SkillEffect::Recover || weak)
            {
                self.use_general_skill(n, id);
            }
            if dispatch.is_none() || order == ReportKind::Aid {
                dispatch = Some((order, pos));
            }
        }
        if let Some((kind, pos)) = dispatch.filter(|(kind, _)| report || *kind == ReportKind::Aid) {
            self.general_report(id, kind, pos);
        }
    }

    fn command_general(&mut self, n: usize, id: usize, troops: &[Handle]) {
        let Some(lead) = troops.iter().filter_map(|&h| self.unit(h)).find(|u| u.on_map()) else {
            return;
        };
        let pos = lead.pos;
        let sight = lead.kind.sight();
        let doctrine = GENERALS[id].doctrine;
        let mut post = self.generals[id].post;
        if matches!(doctrine, Doctrine::Guard | Doctrine::Ambush) && self.tile_owner(post) != Some(n) {
            post = self.general_home(n, pos);
            self.generals[id].post = post;
        }
        let mut strength = 0.0;
        let mut maximum = 0.0;
        for u in troops.iter().filter_map(|&h| self.unit(h)).filter(|u| u.on_map()) {
            strength += u.hp;
            maximum += u.max_hp();
        }
        let hp = strength / maximum.max(1.0);
        let enemy = self
            .nearest_enemy_unit(n, pos, sight * 1.35)
            .filter(|&i| doctrine != Doctrine::Guard || self.units[i].pos.dist(post) <= GUARD_RADIUS);
        let retreat = doctrine == Doctrine::Raid && hp < 0.55;
        let mut order = ReportKind::Hold;
        let mut destination = None;
        let mut target = None;
        if retreat {
            order = ReportKind::Withdraw;
            destination = Some(self.general_home(n, pos));
        } else if let Some(i) = enemy {
            order = ReportKind::Engage;
            target = Some(Target::Unit(self.uh(i)));
        } else {
            match doctrine {
                Doctrine::Advance | Doctrine::Raid => {
                    let score = |b: &Building| {
                        let defense = if doctrine == Doctrine::Raid {
                            18.0 * b.hp / b.kind.max_hp() + if b.kind == BKind::Capital { 18.0 } else { 0.0 }
                        } else {
                            0.0
                        };
                        pos.dist(b.center()) + defense
                    };
                    if let Some((i, _)) = self
                        .blds
                        .iter()
                        .enumerate()
                        .filter(|(_, b)| {
                            b.alive
                                && b.kind.city()
                                && self.at_war(n, b.nation as usize)
                                && (self.same_land(pos, b.center())
                                    || self.has_ships(n) && pos.dist(b.center()) < 100.0)
                        })
                        .min_by(|(_, a), (_, b)| score(a).total_cmp(&score(b)))
                    {
                        order = ReportKind::Advance;
                        target = Some(Target::Bld(self.bh(i)));
                    } else {
                        destination = Some(self.general_home(n, pos));
                    }
                }
                Doctrine::Guard => {
                    destination = Some(post);
                }
                Doctrine::Ambush => {
                    let (x, y) = post.tile();
                    let cover = (-8..=8)
                        .flat_map(|dy| (-8..=8).map(move |dx| (x + dx, y + dy)))
                        .filter(|&(x, y)| {
                            Map::inb(x, y)
                                && matches!(self.map.terrain[Map::idx(x, y)], Terrain::Forest | Terrain::Hill)
                        })
                        .map(|(x, y)| v2(x as f32 + 0.5, y as f32 + 0.5))
                        .filter(|&p| self.passable_at(p) && self.same_land(p, post) && self.tile_owner(p) == Some(n))
                        .min_by(|a, b| a.dist(post).total_cmp(&b.dist(post)));
                    destination = Some(cover.unwrap_or(post));
                }
            }
        }
        let ready: Vec<_> = troops.iter().copied().filter(|&h| self.unit(h).is_some_and(|u| {
            if !u.on_map() || matches!(u.order, Order::Ferry(..) | Order::Board(_)) {
                return false;
            }
            if let Some(t) = target {
                return u.order != Order::Attack(t) && (order == ReportKind::Engage
                    || !matches!(u.order, Order::Attack(Target::Unit(h)) if self.unit(h).is_some_and(|e| u.pos.dist(e.pos) <= u.kind.sight())));
            }
            destination.is_some_and(|p| u.pos.dist(p) > 3.0
                && !matches!(u.order, Order::Move(g) if g.dist(p) <= 4.0))
        })).collect();
        if !ready.is_empty() {
            if let Some(t) = target {
                self.attack_units(&ready, t);
            } else if let Some(p) = destination {
                self.move_units(&ready, p, false);
            }
        }
        let report = if enemy.is_some() && hp < 0.62 {
            ReportKind::Aid
        } else {
            order
        };
        self.general_report(id, report, pos);
        if (n != self.player || self.ai_player)
            && (enemy.is_some()
                || order == ReportKind::Advance
                    && GENERALS[id].effect == SkillEffect::Siege
                    && target
                        .and_then(|t| self.target_info(t))
                        .is_some_and(|(p, _, _)| pos.dist(p) < 7.0))
        {
            if GENERALS[id].effect != SkillEffect::Recover || hp < 0.75 {
                self.use_general_skill(n, id);
            }
        }
    }

    fn general_report(&mut self, id: usize, report: ReportKind, pos: V2) {
        let general = &mut self.generals[id];
        if general
            .last_order
            .is_none_or(|r| r.kind != report || self.time - r.time >= REPORT_REPEAT)
        {
            let update = GeneralReport {
                kind: report,
                pos,
                time: self.time,
            };
            general.last_order = Some(update);
            if report == ReportKind::Aid
                || general
                    .report
                    .is_none_or(|r| r.kind != ReportKind::Skill || self.time - r.time > 5.0)
            {
                general.report = Some(update);
            }
        }
    }

    fn tile_owner(&self, p: V2) -> Option<usize> {
        let (x, y) = p.tile();
        Map::inb(x, y).then(|| self.owner[Map::idx(x, y)] as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barracks_assignment_applies_when_training_completes() {
        let mut w = World::new(101);
        let n = MONGOL;
        w.player = n;
        w.nations[n].res = [1000.0; 3];
        let capital = w.nations[n].capital.unwrap();
        let pos = w.spawn_point(capital).unwrap();
        let existing = w.spawn_unit(n, UT_HORSE_ARCHER, pos, 1.0);
        let (cx, cy) = w.nations[n].home.tile();
        let (x, y) = (-8..=8)
            .flat_map(|dy| (-8..=8).map(move |dx| (cx + dx, cy + dy)))
            .find(|&(x, y)| w.can_place(n, BKind::Barracks, x, y).is_ok())
            .unwrap();
        let barracks = w.spawn_building(n, BKind::Barracks, x, y, true);
        let horse_archer = ROSTERS[n]
            .iter()
            .copied()
            .find(|&ut| udef(ut).class == UnitKind::Cavalry && udef(ut).range > 1.5)
            .unwrap();
        w.recruit_general(n, 0).unwrap();
        assert_eq!(w.nations[n].res, [880.0, 1000.0, 950.0]);
        assert!(w.recruit_general(JURCHEN, 0).is_err());
        for id in 1..GENERAL_LIMIT {
            w.recruit_general(n, id).unwrap();
        }
        assert!(w.recruit_general(n, GENERAL_LIMIT).is_err());
        assert_eq!(w.assign_general_facilities(n, 0, &[capital]), 0);
        assert_eq!(w.assign_general_facilities(n, 0, &[barracks]), 1);
        assert_eq!(w.general_of(w.unit(existing).unwrap()), None);
        assert!(w.enqueue(barracks, horse_archer).is_ok());
        w.update_buildings(100.0);
        let first = w.general_troops(0)[0];
        assert!(w.use_general_skill(n, 0));
        assert!(!w.use_general_skill(n, 0));
        let u = w.unit(first).unwrap();
        assert_eq!(w.general_training(u), 1.08);
        assert!((w.general_skill(u, SkillEffect::Field) - 0.35).abs() < 0.001);
        w.time += SKILL_DURATION;
        assert_eq!(w.general_skill(w.unit(first).unwrap(), SkillEffect::Field), 0.0);
        assert!(w.enqueue(barracks, horse_archer).is_ok());
        assert_eq!(w.assign_general_facilities(n, 1, &[barracks]), 1);
        w.update_buildings(100.0);
        let second = w.general_troops(1)[0];
        assert_eq!(w.general_of(w.unit(first).unwrap()), Some(0));
        assert!(w.recall_general(n, 0));
        assert!(w.general_troops(0).is_empty());
        assert_eq!(w.generals[0].nation as usize, n);
        assert_eq!(w.general_of(w.unit(first).unwrap()), None);
        assert_eq!(w.general_of(w.unit(second).unwrap()), Some(1));
        assert!(w.recall_general(n, 1));
        assert_eq!(w.production_general(w.bld(barracks).unwrap()), None);
        assert_eq!(w.general_of(w.unit(second).unwrap()), None);
    }

    #[test]
    fn harbor_assigns_new_ships_and_ignores_destroyed_facilities() {
        let mut w = World::new(12345);
        let n = JAPAN;
        w.player = n;
        w.nations[n].res = [1000.0; 3];
        let town = w
            .blds
            .iter()
            .find(|b| {
                b.alive
                    && b.nation as usize == n
                    && b.kind == BKind::Town
                    && tile_to_ll(b.center().x, b.center().y).0 < 132.0
            })
            .unwrap()
            .center();
        let (cx, cy) = town.tile();
        let (x, y) = (-12..=12)
            .flat_map(|dy| (-12..=12).map(move |dx| (cx + dx, cy + dy)))
            .find(|&(x, y)| w.can_place(n, BKind::Port, x, y).is_ok())
            .unwrap();
        let port = w.spawn_building(n, BKind::Port, x, y, true);
        w.recruit_general(n, 20).unwrap();
        assert_eq!(w.assign_general_facilities(n, 20, &[port]), 1);
        w.enqueue(port, native_ut(n, UnitKind::Ship)).unwrap();
        w.update_buildings(100.0);
        let ship = w.general_troops(20)[0];
        assert_eq!(w.unit(ship).unwrap().kind, UnitKind::Ship);
        w.update_generals();
        assert_eq!(w.generals[20].report.unwrap().kind, ReportKind::Hold);
        w.remove_building(port.idx as usize);
        assert_eq!(w.general_facilities(20), 0);
        assert_eq!(w.general_of(w.unit(ship).unwrap()), Some(20));
        let rebuilt = w.spawn_building(n, BKind::Port, x, y, true);
        assert_eq!(w.production_general(w.bld(rebuilt).unwrap()), None);
    }

    #[test]
    fn delegated_force_engages_and_can_fight_heaven_in_resistance() {
        let mut w = World::new(102);
        let n = JURCHEN;
        w.player = n;
        w.nations[n].res = [1000.0; 3];
        let capital = w.nations[n].capital.unwrap();
        let pos = w.spawn_point(capital).unwrap();
        let troop = w.spawn_unit(n, UT_CAV, pos, 1.0);
        let enemy = w.spawn_unit(MONGOL, UT_INF, pos + v2(1.0, 0.0), 4.0);
        w.unit_mut(enemy).unwrap().divine = true;
        w.declare_war(n, MONGOL, true);
        w.recruit_general(n, 15).unwrap();
        let (x, y) = pos.tile();
        let barracks = w.spawn_building(n, BKind::Barracks, x + 3, y, true);
        assert_eq!(w.assign_general_facilities(n, 15, &[barracks]), 1);
        assert!(w.assign_produced_unit(barracks, troop));
        w.rebuild_grid();
        let issued = w.player_orders;
        w.update_generals();
        assert_eq!(w.unit(troop).unwrap().order, Order::Attack(Target::Unit(enemy)));
        assert_eq!(w.generals[15].report.unwrap().kind, ReportKind::Engage);
        assert_eq!(w.player_orders, issued);
        let hp = w.unit(enemy).unwrap().hp;
        w.damage_unit(enemy.idx as usize, 1.0, Some(troop), n);
        assert_eq!(w.unit(enemy).unwrap().hp, hp);
        w.tengri_resistance = true;
        w.damage_unit(enemy.idx as usize, 1.0, Some(troop), n);
        assert_eq!(w.unit(enemy).unwrap().hp, hp - 1.0);
        assert!(w.general_protects_city(capital.idx as usize));
        w.recall_general(n, 15);
        assert!(!w.general_protects_city(capital.idx as usize));
    }
}
