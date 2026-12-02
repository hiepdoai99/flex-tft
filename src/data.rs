use crate::model::*;
use std::collections::BTreeSet;

pub const MAX_JSON_BYTES: u64 = 4 * 1024 * 1024;

pub fn current_dataset() -> Dataset {
    let data: Dataset =
        serde_json::from_str(include_str!("../data/set19.json")).expect("bundled Set 19 JSON");
    validate_dataset(&data).expect("valid bundled Set 19 dataset");
    data
}

pub fn parse_dataset(text: &str) -> Result<Dataset, String> {
    if text.len() as u64 > MAX_JSON_BYTES {
        return Err("JSON lớn hơn 4 MB".into());
    }
    let data = serde_json::from_str(text).map_err(|e| format!("JSON không hợp lệ: {e}"))?;
    validate_dataset(&data)?;
    Ok(data)
}

pub fn patch_key(patch: &str) -> Option<(u16, u16, String)> {
    let (major, rest) = patch.split_once('.')?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        return None;
    }
    let suffix = rest.strip_prefix(&digits)?;
    if suffix.len() > 1 || !suffix.chars().all(|c| c.is_ascii_lowercase()) {
        return None;
    }
    Some((major.parse().ok()?, digits.parse().ok()?, suffix.into()))
}

pub fn is_older(incoming: &Dataset, current: &Dataset) -> bool {
    if incoming.set != current.set {
        return false;
    }
    match (patch_key(&incoming.patch), patch_key(&current.patch)) {
        (Some(a), Some(b)) => a < b || (a == b && incoming.updated_at < current.updated_at),
        _ => false,
    }
}

pub fn preferred_dataset(cached: Option<Dataset>) -> Dataset {
    let bundled = current_dataset();
    cached
        .filter(|d| !d.demo && d.set == bundled.set && !is_older(d, &bundled))
        .unwrap_or(bundled)
}

fn valid_tier(tier: &str) -> bool {
    ["S", "A+", "A", "B+", "B", "C", "D", "?"].contains(&tier)
}

pub fn demo_dataset() -> Dataset {
    let data: Dataset =
        serde_json::from_str(include_str!("../data/demo.json")).expect("bundled JSON");
    validate_dataset(&data).expect("valid bundled dataset");
    data
}

impl Dataset {
    pub fn champion(&self, id: &str) -> &Champion {
        self.champions
            .iter()
            .find(|c| c.id == id)
            .expect("validated champion reference")
    }
    pub fn item(&self, id: &str) -> &Item {
        self.items
            .iter()
            .find(|i| i.id == id)
            .expect("validated item reference")
    }
    pub fn augment(&self, id: &str) -> &Augment {
        self.augments
            .iter()
            .find(|a| a.id == id)
            .expect("validated augment reference")
    }
}

fn unique_ids<'a>(
    ids: impl Iterator<Item = &'a str>,
    label: &str,
) -> Result<BTreeSet<String>, String> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if id.is_empty() || id.len() > 100 || !seen.insert(id.to_string()) {
            return Err(format!("{label}: ID trống, quá dài hoặc trùng: {id}"));
        }
    }
    Ok(seen)
}

pub fn validate_dataset(d: &Dataset) -> Result<(), String> {
    if d.schema_version != 1 {
        return Err("Chỉ hỗ trợ schema_version = 1".into());
    }
    if d.set.trim().is_empty() || d.patch.trim().is_empty() || d.updated_at.trim().is_empty() {
        return Err("Thiếu set, patch hoặc updated_at".into());
    }
    if d.champions.is_empty()
        || d.comps.is_empty()
        || d.champions.len() > 250
        || d.comps.len() > 100
        || d.augments.len() > 1000
        || d.items.len() > 300
        || d.traits.len() > 100
    {
        return Err("Cần 1–250 tướng, 1–100 đội hình; tối đa 1000 lõi, 300 đồ, 100 tộc hệ".into());
    }
    let champions = unique_ids(d.champions.iter().map(|x| x.id.as_str()), "Tướng")?;
    let traits = unique_ids(d.traits.iter().map(|x| x.id.as_str()), "Tộc hệ")?;
    let items = unique_ids(d.items.iter().map(|x| x.id.as_str()), "Trang bị")?;
    unique_ids(d.augments.iter().map(|x| x.id.as_str()), "Lõi")?;
    unique_ids(d.comps.iter().map(|x| x.id.as_str()), "Đội hình")?;
    for c in &d.champions {
        if !(1..=7).contains(&c.cost)
            || c.name.trim().is_empty()
            || c.traits.iter().any(|t| !traits.contains(t))
        {
            return Err(format!("Tướng {}: giá, tên hoặc tộc hệ không hợp lệ", c.id));
        }
        unique_ids(c.traits.iter().map(String::as_str), "Tộc hệ của tướng")?;
    }
    for t in &d.traits {
        if t.breakpoints.is_empty()
            || t.breakpoints.contains(&0)
            || t.breakpoints.windows(2).any(|w| w[0] >= w[1])
        {
            return Err(format!("Mốc tộc hệ {} phải tăng dần và lớn hơn 0", t.id));
        }
    }
    for a in &d.augments {
        if !valid_tier(&a.tier) || a.source.trim().is_empty() {
            return Err(format!("Lõi {}: cần tier S/A+/A/B+/B/C/D/? và nguồn", a.id));
        }
    }
    for c in &d.comps {
        if !(4..=10).contains(&c.target_level)
            || c.units.is_empty()
            || c.units.len() > c.target_level as usize
            || c.items.is_empty()
            || c.items.len() > 3
            || !["reroll", "fast_8", "fast_9"].contains(&c.style.as_str())
            || !valid_tier(&c.tier)
            || c.source.trim().is_empty()
        {
            return Err(format!(
                "Đội hình {}: sai cấp, số tướng, đồ (1–3), kiểu chơi, tier hoặc thiếu nguồn",
                c.id
            ));
        }
        unique_ids(c.units.iter().map(String::as_str), "Tướng đội hình")?;
        if !c.units.contains(&c.carry)
            || c.units.iter().any(|u| !champions.contains(u))
            || c.items.iter().any(|i| !items.contains(i))
        {
            return Err(format!(
                "Đội hình {} tham chiếu tướng, carry hoặc đồ không tồn tại",
                c.id
            ));
        }
    }
    Ok(())
}

pub fn validate_state(s: &GameState, d: &Dataset) -> Result<(), String> {
    if s.dataset_set != d.set || s.dataset_patch != d.patch {
        return Err("Trận lưu thuộc set/patch khác. Nạp đúng bộ dữ liệu trước.".into());
    }
    if !(2..=7).contains(&s.stage)
        || !(1..=7).contains(&s.round)
        || !(2..=10).contains(&s.level)
        || s.hp > 100
        || s.gold > 999
        || !(-20..=20).contains(&s.streak)
    {
        return Err("Vòng, cấp, máu, vàng hoặc chuỗi nằm ngoài phạm vi".into());
    }
    if s.board.len() > s.level as usize
        || s.bench.len() > 9
        || s.shop.len() > 5
        || s.components.len() > 32
        || s.selected_augments.len() > 3
        || s.offered_augments.len() > 3
    {
        return Err(
            "Vượt giới hạn bàn/cấp, hàng chờ (9), cửa hàng (5), mảnh đồ (32) hoặc lõi (3)".into(),
        );
    }
    for u in s.board.iter().chain(&s.bench).chain(&s.shop) {
        if !(1..=3).contains(&u.stars) || !d.champions.iter().any(|c| c.id == u.id) {
            return Err(format!("Tướng/sao không hợp lệ: {}", u.id));
        }
    }
    if s.shop.iter().any(|u| u.stars != 1) {
        return Err("Tướng cửa hàng phải 1 sao".into());
    }
    for ids in [&s.selected_augments, &s.offered_augments] {
        unique_ids(ids.iter().map(String::as_str), "Lõi đã chọn/được mời")?;
        if ids.iter().any(|id| !d.augments.iter().any(|a| a.id == *id)) {
            return Err("Lõi không tồn tại trong dữ liệu".into());
        }
    }
    if s.offered_augments
        .iter()
        .any(|id| s.selected_augments.contains(id))
    {
        return Err("Lõi đã chọn không thể đồng thời ở danh sách đang cân nhắc".into());
    }
    unique_ids(
        s.contested_comps.iter().map(String::as_str),
        "Đội hình bị tranh",
    )?;
    if s.contested_comps
        .iter()
        .any(|id| !d.comps.iter().any(|c| c.id == *id))
    {
        return Err("Đội hình bị tranh không tồn tại".into());
    }
    Ok(())
}
