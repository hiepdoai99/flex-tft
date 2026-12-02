use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dataset {
    pub schema_version: u32,
    pub set: String,
    pub patch: String,
    pub updated_at: String,
    pub demo: bool,
    pub notes: String,
    pub sources: Vec<Source>,
    pub champions: Vec<Champion>,
    pub traits: Vec<Trait>,
    pub items: Vec<Item>,
    pub augments: Vec<Augment>,
    pub comps: Vec<Comp>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub name: String,
    pub url: String,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Champion {
    pub id: String,
    pub name: String,
    pub cost: u8,
    pub role: Role,
    pub traits: Vec<String>,
    #[serde(default)]
    pub unlock_condition: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Tank,
    Ad,
    Ap,
    Support,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trait {
    pub id: String,
    pub name: String,
    pub breakpoints: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub components: [Component; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Component {
    Sword,
    Bow,
    Rod,
    Tear,
    Vest,
    Cloak,
    Belt,
    Glove,
}

impl Component {
    pub const ALL: [Self; 8] = [
        Self::Sword,
        Self::Bow,
        Self::Rod,
        Self::Tear,
        Self::Vest,
        Self::Cloak,
        Self::Belt,
        Self::Glove,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Sword => "Kiếm B.F.",
            Self::Bow => "Cung Gỗ",
            Self::Rod => "Gậy Quá Khổ",
            Self::Tear => "Nước Mắt",
            Self::Vest => "Giáp Lưới",
            Self::Cloak => "Áo Choàng Bạc",
            Self::Belt => "Đai Khổng Lồ",
            Self::Glove => "Găng Đấu Tập",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Augment {
    pub id: String,
    pub name: String,
    pub tier: String,
    pub description: String,
    pub tags: Vec<String>,
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Comp {
    pub id: String,
    pub name: String,
    pub tier: String,
    pub style: String,
    pub target_level: u8,
    pub carry: String,
    pub units: Vec<String>,
    pub items: Vec<String>,
    pub augment_tags: Vec<String>,
    pub notes: String,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unit {
    pub id: String,
    pub stars: u8,
}

impl Unit {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.into(),
            stars: 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strategy {
    Auto,
    WinStreak,
    LoseStreak,
}

impl Strategy {
    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "Cân bằng",
            Self::WinStreak => "Giữ máu / chuỗi thắng",
            Self::LoseStreak => "Chuỗi thua / tích lợi tức",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameState {
    pub dataset_set: String,
    pub dataset_patch: String,
    pub stage: u8,
    pub round: u8,
    pub level: u8,
    pub hp: u8,
    pub gold: u16,
    /// Positive = wins, negative = losses.
    pub streak: i8,
    pub strategy: Strategy,
    pub board: Vec<Unit>,
    pub bench: Vec<Unit>,
    pub shop: Vec<Unit>,
    pub components: Vec<Component>,
    pub selected_augments: Vec<String>,
    pub offered_augments: Vec<String>,
    pub contested_comps: Vec<String>,
}

impl GameState {
    pub fn empty(data: &Dataset) -> Self {
        Self {
            dataset_set: data.set.clone(),
            dataset_patch: data.patch.clone(),
            stage: 2,
            round: 1,
            level: 4,
            hp: 100,
            gold: 10,
            streak: 0,
            strategy: Strategy::Auto,
            board: vec![],
            bench: vec![],
            shop: vec![],
            components: vec![],
            selected_augments: vec![],
            offered_augments: vec![],
            contested_comps: vec![],
        }
    }

    pub fn demo(data: &Dataset) -> Self {
        let mut state = Self::empty(data);
        state.stage = 3;
        state.round = 2;
        state.level = 6;
        state.hp = 72;
        state.gold = 42;
        state.board = vec![
            Unit {
                id: "amumu".into(),
                stars: 2,
            },
            Unit::new("blitzcrank"),
            Unit::new("nocturne"),
            Unit::new("kogmaw"),
            Unit::new("darius"),
            Unit::new("vander"),
        ];
        state.bench = vec![Unit::new("scar"), Unit::new("zeri")];
        state.shop = vec![
            Unit::new("illaoi"),
            Unit::new("cassiopeia"),
            Unit::new("swain"),
        ];
        state.components = vec![
            Component::Bow,
            Component::Rod,
            Component::Sword,
            Component::Tear,
            Component::Vest,
            Component::Belt,
        ];
        state.offered_augments = vec![
            "combat_training".into(),
            "magic_wand".into(),
            "rich_get_richer".into(),
        ];
        state
    }

    pub fn example(data: &Dataset) -> Self {
        if data.demo {
            return Self::demo(data);
        }
        let mut state = Self::empty(data);
        let comp = &data.comps[0];
        state.stage = 3;
        state.round = 2;
        state.level = 6;
        state.hp = 72;
        state.gold = 42;
        state.board = comp.units.iter().take(6).map(|id| Unit::new(id)).collect();
        if let Some(first) = state.board.first_mut() {
            first.stars = 2;
        }
        state.bench = comp
            .units
            .iter()
            .skip(6)
            .take(2)
            .map(|id| Unit::new(id))
            .collect();
        state.shop = data
            .champions
            .iter()
            .filter(|c| {
                c.unlock_condition.is_none()
                    && c.cost <= 4
                    && !state.board.iter().chain(&state.bench).any(|u| u.id == c.id)
            })
            .take(5)
            .map(|c| Unit::new(&c.id))
            .collect();
        for id in comp.items.iter().take(3) {
            state
                .components
                .extend_from_slice(&data.item(id).components);
        }
        state.offered_augments = data
            .augments
            .iter()
            .filter(|a| a.tier == "S" || a.tier == "A+")
            .take(3)
            .map(|a| a.id.clone())
            .collect();
        state
    }
}
