use crate::model::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct CompAdvice {
    pub comp_id: String,
    pub score: f32,
    pub units_score: f32,
    pub items_score: f32,
    pub augment_score: f32,
    pub economy_score: f32,
    pub meta_score: f32,
    pub contest_score: f32,
    pub owned: Vec<String>,
    pub missing: Vec<String>,
    pub craftable: Vec<String>,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct AugmentAdvice {
    pub id: String,
    pub score: f32,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Bench {
        index: usize,
        replace: Option<usize>,
    },
    Shop {
        index: usize,
        replace: Option<usize>,
    },
}

#[derive(Clone, Debug)]
pub struct MoveAdvice {
    pub action: Action,
    pub title: String,
    pub reason: String,
    pub delta: f32,
}

#[derive(Clone, Debug)]
pub struct EconomyAdvice {
    pub title: String,
    pub lines: Vec<String>,
    pub interest: u16,
}

#[derive(Clone, Debug)]
pub struct TraitCount {
    pub name: String,
    pub count: u8,
    pub active: u8,
    pub next: Option<u8>,
}

pub fn traits(board: &[Unit], d: &Dataset) -> Vec<TraitCount> {
    let unique: BTreeSet<&str> = board.iter().map(|u| u.id.as_str()).collect();
    let mut counts: BTreeMap<&str, u8> = BTreeMap::new();
    for id in unique {
        for t in &d.champion(id).traits {
            *counts.entry(t).or_default() += 1;
        }
    }
    let mut result: Vec<_> = d
        .traits
        .iter()
        .filter_map(|t| {
            let count = *counts.get(t.id.as_str())?;
            // Emissary is active at exactly 1 or 4, unlike ordinary thresholds.
            let active = if t.id == "emissary" {
                if count == 1 || count >= 4 {
                    count.min(4)
                } else {
                    0
                }
            } else {
                t.breakpoints
                    .iter()
                    .copied()
                    .filter(|n| *n <= count)
                    .max()
                    .unwrap_or(0)
            };
            Some(TraitCount {
                name: t.name.clone(),
                count,
                active,
                next: t.breakpoints.iter().copied().find(|n| *n > count),
            })
        })
        .collect();
    result.sort_by(|a, b| {
        b.active
            .cmp(&a.active)
            .then(b.count.cmp(&a.count))
            .then(a.name.cmp(&b.name))
    });
    result
}

/// Exact multiset allocation: each component can be consumed only once.
/// Carry items are limited to three by dataset validation, keeping search bounded.
pub fn craftable_items(comp: &Comp, components: &[Component], d: &Dataset) -> Vec<String> {
    fn search(
        index: usize,
        comp: &Comp,
        pool: &mut Vec<Component>,
        picked: &mut Vec<String>,
        best: &mut Vec<String>,
        d: &Dataset,
    ) {
        if picked.len() > best.len() {
            *best = picked.clone();
        }
        if index == comp.items.len() {
            return;
        }
        let item = d.item(&comp.items[index]);
        let mut remaining = pool.clone();
        let mut possible = true;
        for part in item.components {
            if let Some(pos) = remaining.iter().position(|c| *c == part) {
                remaining.remove(pos);
            } else {
                possible = false;
                break;
            }
        }
        if possible {
            picked.push(item.id.clone());
            search(index + 1, comp, &mut remaining, picked, best, d);
            picked.pop();
        }
        search(index + 1, comp, pool, picked, best, d);
    }
    let mut result = vec![];
    search(
        0,
        comp,
        &mut components.to_vec(),
        &mut vec![],
        &mut result,
        d,
    );
    result
}

fn tier_value(tier: &str) -> f32 {
    match tier {
        "S" => 1.0,
        "A+" => 0.9,
        "A" => 0.8,
        "B+" => 0.7,
        "B" => 0.6,
        "C" => 0.4,
        "D" => 0.2,
        _ => 0.0,
    }
}

pub fn rank_comps(s: &GameState, d: &Dataset) -> Vec<CompAdvice> {
    // Bench is owned; shop is only an available purchase, never owned evidence.
    let owned_ids: BTreeSet<&str> = s
        .board
        .iter()
        .chain(&s.bench)
        .map(|u| u.id.as_str())
        .collect();
    let mut result = vec![];
    for c in &d.comps {
        let owned: Vec<String> = c
            .units
            .iter()
            .filter(|u| owned_ids.contains(u.as_str()))
            .cloned()
            .collect();
        let missing = c
            .units
            .iter()
            .filter(|u| !owned_ids.contains(u.as_str()))
            .cloned()
            .collect();
        let craftable = craftable_items(c, &s.components, d);
        let units_score = 30.0 * owned.len() as f32 / c.units.len() as f32;
        let items_score = 25.0 * craftable.len() as f32 / c.items.len() as f32;
        let relevant_augments = s
            .selected_augments
            .iter()
            .filter(|id| {
                d.augment(id)
                    .tags
                    .iter()
                    .any(|t| c.augment_tags.contains(t))
            })
            .count();
        let augment_score = if s.selected_augments.is_empty() {
            0.0
        } else {
            10.0 * relevant_augments as f32 / s.selected_augments.len() as f32
        };
        let gap = c.target_level.saturating_sub(s.level);
        let economy_score: f32 = if c.style == "reroll" {
            if s.level > c.target_level {
                2.0
            } else if s.gold >= 50 {
                10.0
            } else if s.gold >= 30 {
                7.0
            } else {
                3.0
            }
        } else if gap == 0 {
            10.0
        } else if s.hp <= 35 && gap >= 2 {
            1.0
        } else if s.gold >= 40 {
            8.0
        } else if s.gold >= 20 {
            5.0
        } else {
            2.0
        };
        let meta_score = 15.0 * tier_value(&c.tier);
        let contested = s.contested_comps.contains(&c.id);
        let contest_score = if contested { 0.0 } else { 10.0 };
        let mut reasons = vec![
            format!(
                "Đã có {}/{} tướng của khung trên bàn/hàng chờ.",
                owned.len(),
                c.units.len()
            ),
            format!(
                "Ghép được {}/{} đồ carry từ mảnh rời, không dùng trùng mảnh.",
                craftable.len(),
                c.items.len()
            ),
        ];
        if !owned_ids.contains(c.carry.as_str()) {
            reasons.push(format!(
                "Chưa có carry {}. Cần giữ phương án tạm.",
                d.champion(&c.carry).name
            ));
            if let Some(condition) = &d.champion(&c.carry).unlock_condition {
                reasons.push(format!("Carry cần điều kiện mở khóa: {condition}"));
            }
        }
        if contested {
            reasons.push("Bạn đánh dấu bài này bị tranh: trừ 10 điểm linh hoạt.".into());
        }
        if c.notes.contains("Có trang bị đặc biệt") {
            reasons.push("Khung nguồn có ấn/đồ đặc biệt. Kiểm tra điều kiện ở chi tiết; MVP chưa tính sở hữu các món này.".into());
        }
        if s.hp <= 35 && gap >= 2 {
            reasons.push("Máu thấp và còn xa cấp mục tiêu; ưu tiên ổn định bàn hiện tại.".into());
        }
        if owned.is_empty() && s.components.is_empty() {
            reasons.push("Thiếu dữ liệu đầu vào: thứ tự hiện tại chủ yếu phản ánh tier nguồn, chưa đủ để chốt bài.".into());
        }
        result.push(CompAdvice {
            comp_id: c.id.clone(),
            score: units_score
                + items_score
                + augment_score
                + economy_score
                + meta_score
                + contest_score,
            units_score,
            items_score,
            augment_score,
            economy_score,
            meta_score,
            contest_score,
            owned,
            missing,
            craftable,
            reasons,
        });
    }
    result.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.comp_id.cmp(&b.comp_id)));
    result
}

pub fn rank_augments(s: &GameState, d: &Dataset) -> Vec<AugmentAdvice> {
    // Compare each offer to the best achievable composition with that augment,
    // rather than assuming the current first-ranked comp is already locked in.
    let mut result = vec![];
    let comps = rank_comps(s, d);
    for id in &s.offered_augments {
        let a = d.augment(id);
        let mut score = 40.0 * tier_value(&a.tier);
        let mut reasons = vec![format!(
            "Tier {} theo bộ dữ liệu; không phải thống kê theo trận.",
            a.tier
        )];
        if a.tier == "?" {
            reasons[0] = "Nguồn chưa có tier cho lõi này; không cộng điểm tier.".into();
        }
        if let Some((best, matched)) = comps
            .iter()
            .map(|advice| {
                let c = d.comps.iter().find(|c| c.id == advice.comp_id).unwrap();
                let matched = a.tags.iter().any(|t| c.augment_tags.contains(t));
                (
                    advice.score + if matched { 20.0 } else { 0.0 },
                    (c, matched),
                )
            })
            .max_by(|x, y| x.0.total_cmp(&y.0))
            .map(|(_, pair)| pair)
        {
            if matched {
                score += 25.0;
                reasons.push(format!("Có hướng phối hợp với {}.", best.name));
            }
        }
        if a.tags.iter().any(|t| t == "economy") {
            if s.stage <= 3 && s.hp > 50 {
                score += 20.0;
                reasons.push(
                    "Đầu trận và còn máu: có thời gian chuyển kinh tế thành sức mạnh.".into(),
                );
            } else if s.hp <= 35 || s.stage >= 5 {
                score -= 20.0;
                reasons.push("Ít thời gian hoàn vốn; lõi kinh tế cần được cân nhắc lại.".into());
            }
        }
        if a.tags.iter().any(|t| t == "combat") && (s.hp <= 40 || s.strategy == Strategy::WinStreak)
        {
            score += 20.0;
            reasons.push("Ưu tiên sức mạnh ngay để giữ máu / chuỗi thắng.".into());
        }
        if a.tags.iter().any(|t| t == "health") && s.hp <= 35 {
            score += 20.0;
            reasons.push("Sinh lực đang thấp: giá trị sống sót tăng.".into());
        }
        result.push(AugmentAdvice {
            id: id.clone(),
            score: score.clamp(0.0, 100.0),
            reasons,
        });
    }
    result.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.id.cmp(&b.id)));
    result
}

/// A transparent proxy, not a combat simulator: cost, stars, role balance and
/// active trait thresholds. Composition tier never overrides current strength.
pub fn board_power(board: &[Unit], d: &Dataset) -> f32 {
    let mut power = 0.0;
    let mut tanks = 0;
    let mut carries = 0;
    for u in board {
        let c = d.champion(&u.id);
        let stars = match u.stars {
            3 => 3.24,
            2 => 1.8,
            _ => 1.0,
        };
        power += (4.0 + c.cost as f32 * 2.0) * stars;
        if c.role == Role::Tank {
            tanks += 1;
        }
        if c.role == Role::Ad || c.role == Role::Ap {
            carries += 1;
        }
    }
    for t in traits(board, d) {
        if t.active > 0 {
            power += 3.0 + t.active as f32 * 1.5;
        }
    }
    if board.len() >= 3 && tanks == 0 {
        power -= 15.0;
    }
    if board.len() >= 3 && carries == 0 {
        power -= 15.0;
    }
    power
}

pub fn apply_action(s: &GameState, action: &Action, d: &Dataset) -> Result<GameState, String> {
    let mut next = s.clone();
    let (unit, replace, from_bench) = match *action {
        Action::Bench { index, replace } => {
            let u = next
                .bench
                .get(index)
                .cloned()
                .ok_or("Hàng chờ đã thay đổi")?;
            (u, replace, Some(index))
        }
        Action::Shop { index, replace } => {
            let u = next
                .shop
                .get(index)
                .cloned()
                .ok_or("Cửa hàng đã thay đổi")?;
            let cost = d.champion(&u.id).cost as u16;
            if next.gold < cost {
                return Err("Không đủ vàng mua tướng".into());
            }
            if replace.is_some() && next.bench.len() >= 9 {
                return Err("Hàng chờ đầy; cần chỗ cất tướng bị thay".into());
            }
            next.gold -= cost;
            next.shop.remove(index);
            (u, replace, None)
        }
    };
    if let Some(slot) = replace {
        let old = next
            .board
            .get(slot)
            .cloned()
            .ok_or("Ô bàn đấu không còn hợp lệ")?;
        next.board[slot] = unit;
        if let Some(index) = from_bench {
            next.bench[index] = old;
        } else {
            next.bench.push(old);
        }
    } else {
        if next.board.len() >= next.level as usize {
            return Err("Bàn đấu đã đủ số tướng theo cấp".into());
        }
        next.board.push(unit);
        if let Some(index) = from_bench {
            next.bench.remove(index);
        }
    }
    crate::data::validate_state(&next, d)?;
    Ok(next)
}

pub fn recommend_moves(s: &GameState, d: &Dataset) -> Vec<MoveAdvice> {
    let before = board_power(&s.board, d);
    let mut result = vec![];
    for (from_shop, units) in [(false, &s.bench), (true, &s.shop)] {
        for (index, unit) in units.iter().enumerate() {
            let c = d.champion(&unit.id);
            let slots: Vec<Option<usize>> = if s.board.len() < s.level as usize {
                vec![None]
            } else {
                (0..s.board.len()).map(Some).collect()
            };
            for replace in slots {
                let action = if from_shop {
                    Action::Shop { index, replace }
                } else {
                    Action::Bench { index, replace }
                };
                if let Ok(next) = apply_action(s, &action, d) {
                    let delta = board_power(&next.board, d) - before;
                    if delta <= 0.1 {
                        continue;
                    }
                    let old = replace.map(|i| {
                        format!("{} {}★", d.champion(&s.board[i].id).name, s.board[i].stars)
                    });
                    let title = match old {
                        Some(old) => format!(
                            "{} {} {}★ thay {}",
                            if from_shop { "Mua" } else { "Đưa" },
                            c.name,
                            unit.stars,
                            old
                        ),
                        None => format!(
                            "{} {} {}★ vào ô trống",
                            if from_shop { "Mua" } else { "Đưa" },
                            c.name,
                            unit.stars
                        ),
                    };
                    let mut reason = format!("Điểm sức mạnh ước lượng +{delta:.1}; tính giá tướng, sao, tuyến trước và mốc hệ.");
                    if from_shop {
                        reason.push_str(&format!(
                            " Tốn {} vàng; còn {} vàng (lãi {} → {}).",
                            c.cost,
                            next.gold,
                            (s.gold / 10).min(5),
                            (next.gold / 10).min(5)
                        ));
                    }
                    result.push(MoveAdvice {
                        action,
                        title,
                        reason,
                        delta,
                    });
                }
            }
        }
    }
    result.sort_by(|a, b| b.delta.total_cmp(&a.delta).then(a.title.cmp(&b.title)));
    // Only show the strongest placement for each available unit.
    let mut seen = BTreeSet::new();
    result.retain(|r| {
        let key = match r.action {
            Action::Bench { index, .. } => (false, index),
            Action::Shop { index, .. } => (true, index),
        };
        seen.insert(key)
    });
    result.truncate(4);
    result
}

pub fn economy(s: &GameState) -> EconomyAdvice {
    let interest = (s.gold / 10).min(5);
    let mut lines = vec![format!(
        "Lợi tức từ vàng hiện tại: +{interest}/vòng (chưa tính thu nhập, chuỗi hoặc lõi)."
    )];
    let title;
    if s.hp == 0 {
        title = "Trận đã kết thúc — dùng để xem lại".into();
        lines.push("Khôi phục trạng thái vòng trước để thử các phương án khác.".into());
    } else if s.hp <= 35 {
        title = "Ưu tiên sống sót".into();
        lines.push("Không khuyến nghị chủ động kéo dài chuỗi thua ở mức máu này. Cân nhắc dùng vàng nâng chất lượng bàn ngay.".into());
        lines.push(
            "Chỉ roll nếu có cặp/nâng cấp cụ thể; điểm sức mạnh không dự báo kết quả giao tranh."
                .into(),
        );
    } else if s.strategy == Strategy::LoseStreak && s.stage <= 3 && s.hp > 50 {
        title = "Tích kinh tế, giữ lựa chọn mở".into();
        lines.push(
            "Có thể giữ vàng hướng tới các mốc 10/20/30/40/50. Tránh roll không có mục tiêu."
                .into(),
        );
        lines.push("Giữ đủ sức hạ vài tướng địch để giảm máu mất; xem bàn đối thủ trước khi quyết định giữ chuỗi thua.".into());
        if s.streak > 0 {
            lines.push("Bạn đang có chuỗi thắng: chủ động phá chuỗi có chi phí cơ hội.".into());
        }
    } else if s.strategy == Strategy::LoseStreak {
        title = "Đánh giá lại kế hoạch chuỗi thua".into();
        lines.push("Đã qua đầu trận hoặc máu không còn dư nhiều. Ưu tiên ổn định bàn; không tiếp tục hy sinh máu chỉ để giữ lãi.".into());
    } else if s.strategy == Strategy::WinStreak || s.streak >= 2 {
        title = "Đổi một phần kinh tế lấy sức mạnh".into();
        lines.push("Ưu tiên nâng cấp chắc chắn từ hàng chờ/cửa hàng và ghép đồ phù hợp. Cân nhắc lên cấp khi có tướng tốt để thêm.".into());
        lines.push("So sánh sức mạnh với đối thủ trước khi chi vàng để bảo vệ chuỗi.".into());
    } else {
        title = "Giữ kinh tế, nâng cấp có mục tiêu".into();
        lines.push("Mua nâng cấp rõ ràng; giữ mốc lợi tức nếu bàn đủ ổn. Chọn hướng bài theo đồ và tướng thực sự có.".into());
        if s.gold >= 50 {
            lines.push("Đang đạt trần lợi tức cơ bản: cân nhắc dùng phần dư để lên cấp hoặc roll theo hướng bài.".into());
        }
    }
    EconomyAdvice {
        title,
        lines,
        interest,
    }
}
