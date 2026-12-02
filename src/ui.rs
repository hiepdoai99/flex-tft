use crate::{data, engine, model::*, storage};
use eframe::egui::{self, Color32, RichText};
use std::path::Path;

const ACCENT: Color32 = Color32::from_rgb(79, 224, 189);
const MUTED: Color32 = Color32::from_rgb(160, 174, 197);
const GOLD: Color32 = Color32::from_rgb(244, 196, 105);
const CARD: Color32 = Color32::from_rgb(24, 33, 49);

#[derive(Clone, Copy, PartialEq)]
enum Destination {
    Board,
    Bench,
    Shop,
}

pub struct FlexApp {
    data: Dataset,
    state: GameState,
    history: Vec<GameState>,
    search: String,
    destination: Destination,
    tab: usize,
    dataset_path: String,
    state_path: String,
    message: String,
    error: bool,
    online: crate::online::OnlineUpdate,
    pending_data: Option<Dataset>,
    next_refresh_at: f64,
    augment_search: String,
}

impl FlexApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        ctx.set_theme(egui::Theme::Dark);
        crate::desktop::configure_fonts(ctx);
        let mut style = (*ctx.style()).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = Color32::from_rgb(15, 22, 35);
        style.visuals.window_fill = CARD;
        style.visuals.selection.bg_fill = Color32::from_rgb(33, 91, 86);
        style.visuals.selection.stroke.color = ACCENT;
        style.visuals.override_text_color = Some(Color32::from_rgb(227, 234, 246));
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(16.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(15.0));
        style
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Heading, egui::FontId::proportional(23.0));
        ctx.set_style(style);
        #[cfg(not(target_arch = "wasm32"))]
        let data = data::preferred_dataset(storage::load_dataset_cache());
        #[cfg(target_arch = "wasm32")]
        let data = storage::saved_dataset()
            .filter(|d| !d.demo)
            .unwrap_or_else(|| data::preferred_dataset(storage::load_dataset_cache()));
        let state_path = storage::default_directory()
            .join("session.json")
            .to_string_lossy()
            .into_owned();
        let mut app = Self {
            state: GameState::empty(&data),
            data,
            history: vec![],
            search: String::new(),
            destination: Destination::Board,
            tab: 0,
            dataset_path: String::new(),
            state_path,
            message: "Thêm tướng, đồ và tình trạng trận để bắt đầu. Có thể mở ví dụ để thử.".into(),
            error: false,
            online: Default::default(),
            pending_data: None,
            next_refresh_at: 0.0,
            augment_search: String::new(),
        };
        #[cfg(not(target_arch = "wasm32"))]
        if std::env::args().any(|arg| arg == "--demo") {
            app.state = GameState::example(&app.data);
            app.message =
                "Đang xem bàn ví dụ với dữ liệu hiện có; không phải trạng thái trận thật.".into();
        } else if Path::new(&app.state_path).exists() {
            match storage::load_state(Path::new(&app.state_path), &app.data) {
                Ok(s) => {
                    app.state = s;
                    app.message = "Đã khôi phục bản lưu gần nhất.".into();
                }
                Err(e) => app.notify(format!("Không tự khôi phục: {e}"), true),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if storage::has_saved_state(Path::new(&app.state_path)) {
                match storage::load_state(Path::new(&app.state_path), &app.data) {
                    Ok(s) => {
                        app.state = s;
                        app.message = "Đã khôi phục bản lưu trong trình duyệt này.".into();
                    }
                    Err(e) => app.notify(e, true),
                }
            } else {
                app.state = GameState::example(&app.data);
                app.message =
                    "Bản thử trình duyệt · Đang mở tình huống mẫu. Bấm Trận mới để tự nhập.".into();
            }
        }
        app
    }

    fn notify(&mut self, text: String, error: bool) {
        self.message = text;
        self.error = error;
    }

    fn poll_online(&mut self, ctx: &egui::Context) {
        let time = ctx.input(|i| i.time);
        if time >= self.next_refresh_at && !self.online.busy {
            self.refresh_online(ctx);
        }
        if let Some(result) = self.online.take() {
            match result {
                Ok(payload) => {
                    let data = payload.data;
                    if data::is_older(&data, &self.data) {
                        self.online.status = "Máy chủ đang trả bản cũ hơn dữ liệu hiện có; giữ nguyên bản mới hơn trên máy.".into();
                        return;
                    }
                    self.online.status = format!(
                        "{} · {} · {}",
                        data.patch, data.updated_at, payload.source_status
                    );
                    if let Err(e) = storage::cache_dataset(&data) {
                        self.online
                            .status
                            .push_str(&format!(" · Chưa lưu được cache: {e}"));
                    }
                    if data::validate_state(&self.state, &data).is_ok() {
                        self.data = data;
                        self.pending_data = None;
                        self.history
                            .retain(|s| data::validate_state(s, &self.data).is_ok());
                    } else {
                        self.pending_data = Some(data);
                        self.online.status.push_str(" · Có bản khác patch/ID; vào tab Dữ liệu để nạp, bàn hiện tại được giữ nguyên.");
                    }
                }
                Err(e) => {
                    self.online.status =
                        format!("{e} Tiếp tục dùng dữ liệu {} đã có.", self.data.patch);
                }
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(30));
    }

    fn refresh_online(&mut self, ctx: &egui::Context) {
        self.next_refresh_at = ctx.input(|i| i.time) + 3600.0;
        let context = ctx.clone();
        self.online.start(move || context.request_repaint());
    }

    fn checkpoint(&mut self) {
        if self.history.len() >= 30 {
            self.history.remove(0);
        }
        self.history.push(self.state.clone());
    }

    fn header(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(9.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("FLEX").size(28.0).strong().color(ACCENT));
                ui.label(RichText::new("TFT").size(28.0).strong());
                ui.separator();
                ui.vertical(|ui| {
                    ui.label(RichText::new("Bàn tập xoay bài").strong());
                    ui.label(RichText::new(format!("{}  /  {}", self.data.set, self.data.patch)).small().color(MUTED));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Lưu trận").clicked() {
                        match storage::save_state(Path::new(&self.state_path), &self.state, &self.data) {
                            Ok(()) => self.notify(if cfg!(target_arch = "wasm32") { "Đã lưu trong trình duyệt này. Không đồng bộ qua máy khác.".into() } else { format!("Đã lưu: {}", self.state_path) }, false),
                            Err(e) => self.notify(e, true),
                        }
                    }
                    if ui.add_enabled(!self.history.is_empty(), egui::Button::new("Hoàn tác")).clicked() {
                        self.state = self.history.pop().unwrap();
                        self.notify("Đã hoàn tác thay đổi gần nhất.".into(), false);
                    }
                    if ui.button("Mở ví dụ").clicked() {
                        self.checkpoint();
                        self.state = GameState::example(&self.data);
                        self.notify("Đang xem bàn ví dụ với dữ liệu hiện có; không phải trạng thái trận thật.".into(), false);
                    }
                    if ui.button("Trận mới").clicked() {
                        self.checkpoint(); self.state = GameState::empty(&self.data);
                        self.notify("Đã tạo bàn trống. Hoàn tác để khôi phục bàn trước.".into(), false);
                    }
                });
            });
            ui.add_space(9.0);
        });
        egui::TopBottomPanel::bottom("footer").show(ctx, |ui| {
            ui.add_space(5.0);
            ui.label(RichText::new(&self.message).color(if self.error { Color32::LIGHT_RED } else { ACCENT }));
            ui.label(RichText::new(if self.data.demo { "DỮ LIỆU MẪU · Tier và điểm minh họa · Nhập thủ công · Không dự báo giao tranh" } else { "Dữ liệu có nguồn theo patch · Điểm phù hợp không phải xác suất thắng · Nhập thủ công" }).small().color(MUTED));
            ui.add_space(5.0);
        });
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("inputs").exact_width(290.0).resizable(false).show(ctx, |ui| {
            egui::ScrollArea::vertical().id_salt("inputs_scroll").show(ui, |ui| {
                ui.add_space(12.0);
                ui.heading("Tình trạng trận");
                ui.label(RichText::new("Bạn nhập · app phân tích").color(MUTED));
                let before = self.state.clone();
                egui::Grid::new("stats").num_columns(2).spacing([16.0, 12.0]).show(ui, |ui| {
                    ui.label("Vòng đấu");
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut self.state.stage).range(2..=7));
                        ui.label("–");
                        ui.add(egui::DragValue::new(&mut self.state.round).range(1..=7));
                    }); ui.end_row();
                    ui.label("Cấp độ");
                    ui.add(egui::DragValue::new(&mut self.state.level).range(2..=10)); ui.end_row();
                    ui.label("Máu"); ui.add(egui::DragValue::new(&mut self.state.hp).range(0..=100).suffix(" HP")); ui.end_row();
                    ui.label("Vàng"); ui.add(egui::DragValue::new(&mut self.state.gold).range(0..=999).suffix(" G")); ui.end_row();
                    ui.label("Chuỗi (+/−)"); ui.add(egui::DragValue::new(&mut self.state.streak).range(-20..=20)); ui.end_row();
                });
                if self.state.board.len() > self.state.level as usize {
                    self.state.level = before.level;
                    self.notify("Chuyển bớt tướng khỏi bàn trước khi giảm cấp.".into(), true);
                }
                if serde_json::to_string(&before).ok() != serde_json::to_string(&self.state).ok() {
                    if self.history.len() >= 30 { self.history.remove(0); }
                    self.history.push(before);
                }
                ui.label(RichText::new("Chuỗi âm = thua, dương = thắng").small().color(MUTED));
                ui.add_space(8.0);
                ui.label(RichText::new("Kế hoạch kinh tế").strong());
                for strategy in [Strategy::Auto, Strategy::WinStreak, Strategy::LoseStreak] {
                    if ui.selectable_label(self.state.strategy == strategy, strategy.name()).clicked() {
                        self.checkpoint(); self.state.strategy = strategy;
                    }
                }
                ui.separator();
                ui.heading("Thêm tướng");
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.destination, Destination::Board, "Bàn");
                    ui.selectable_value(&mut self.destination, Destination::Bench, "Chờ");
                    ui.selectable_value(&mut self.destination, Destination::Shop, "Shop");
                });
                ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Tìm tên tướng...").desired_width(f32::INFINITY));
                let search = self.search.to_lowercase();
                let mut champions: Vec<_> = self.data.champions.iter().filter(|c| c.name.to_lowercase().contains(&search) || c.id.contains(&search)).cloned().collect();
                champions.sort_by(|a,b| a.cost.cmp(&b.cost).then(a.name.cmp(&b.name)));
                for c in champions {
                    let label = format!("+  {}  ·  {} G", c.name, c.cost);
                    if ui.add_sized([ui.available_width(), 31.0], egui::Button::new(RichText::new(label).color(cost_color(c.cost))).fill(CARD)).on_hover_text(c.unlock_condition.as_deref().unwrap_or("Thêm tướng vào trạng thái nhập tay")).clicked() {
                        let allowed = match self.destination { Destination::Board => self.state.board.len() < self.state.level as usize, Destination::Bench => self.state.bench.len() < 9, Destination::Shop => self.state.shop.len() < 5 };
                        if allowed {
                            self.checkpoint();
                            match self.destination { Destination::Board => self.state.board.push(Unit::new(&c.id)), Destination::Bench => self.state.bench.push(Unit::new(&c.id)), Destination::Shop => self.state.shop.push(Unit::new(&c.id)) }
                            self.notify(format!("Đã nhập {}. Nhập trạng thái không trừ vàng; nút áp dụng giả lập có trừ vàng mua.", c.name), false);
                        } else { self.notify("Khu vực đã đầy. Xóa hoặc chuyển bớt tướng trước.".into(), true); }
                    }
                }
            });
        });
    }

    fn unit_section(&mut self, ui: &mut egui::Ui, dest: Destination, title: &str) {
        let units = match dest {
            Destination::Board => self.state.board.clone(),
            Destination::Bench => self.state.bench.clone(),
            Destination::Shop => self.state.shop.clone(),
        };
        let limit = match dest {
            Destination::Board => self.state.level as usize,
            Destination::Bench => 9,
            Destination::Shop => 5,
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(title).size(20.0).strong());
            ui.label(RichText::new(format!("{} / {limit}", units.len())).color(MUTED));
        });
        if units.is_empty() {
            egui::Frame::new()
                .fill(CARD)
                .inner_margin(15.0)
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label(RichText::new("Chọn khu vực và thêm tướng ở cột trái.").color(MUTED));
                });
        }
        let columns = if ui.available_width() > 640.0 { 3 } else { 2 };
        let width = (ui.available_width() - 8.0 * (columns - 1) as f32 - 20.0 * columns as f32)
            / columns as f32;
        let mut remove = None;
        let mut star_change = None;
        let mut transfer = None;
        egui::Grid::new(format!("units_{title}"))
            .num_columns(columns)
            .spacing([8.0, 8.0])
            .show(ui, |ui| {
                for (index, unit) in units.iter().enumerate() {
                    let c = self.data.champion(&unit.id);
                    egui::Frame::new()
                        .fill(CARD)
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            cost_color(c.cost).gamma_multiply(0.45),
                        ))
                        .corner_radius(7.0)
                        .inner_margin(9.0)
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(width.max(120.0));
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(&c.name).strong().color(cost_color(c.cost)),
                                    );
                                    if ui
                                        .small_button("×")
                                        .on_hover_text("Xóa khỏi trạng thái nhập")
                                        .clicked()
                                    {
                                        remove = Some(index);
                                    }
                                });
                                ui.label(
                                    RichText::new(format!("{} G · {}", c.cost, role_name(c.role)))
                                        .small()
                                        .color(MUTED),
                                );
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("★".repeat(unit.stars as usize)).color(GOLD),
                                    );
                                    if dest != Destination::Shop {
                                        if ui.small_button("−").clicked() && unit.stars > 1 {
                                            star_change = Some((index, unit.stars - 1));
                                        }
                                        if ui.small_button("+").clicked() && unit.stars < 3 {
                                            star_change = Some((index, unit.stars + 1));
                                        }
                                    }
                                });
                                if dest == Destination::Board
                                    && ui.small_button("Về hàng chờ").clicked()
                                {
                                    transfer = Some(index);
                                }
                                if dest == Destination::Bench
                                    && ui.small_button("Lên bàn").clicked()
                                {
                                    transfer = Some(index);
                                }
                            });
                        });
                    if (index + 1) % columns == 0 {
                        ui.end_row();
                    }
                }
            });
        if let Some(index) = remove {
            self.checkpoint();
            match dest {
                Destination::Board => {
                    self.state.board.remove(index);
                }
                Destination::Bench => {
                    self.state.bench.remove(index);
                }
                Destination::Shop => {
                    self.state.shop.remove(index);
                }
            }
        } else if let Some((index, stars)) = star_change {
            self.checkpoint();
            match dest {
                Destination::Board => self.state.board[index].stars = stars,
                Destination::Bench => self.state.bench[index].stars = stars,
                Destination::Shop => {}
            }
        } else if let Some(index) = transfer {
            if dest == Destination::Board && self.state.bench.len() < 9 {
                self.checkpoint();
                let unit = self.state.board.remove(index);
                self.state.bench.push(unit);
            } else if dest == Destination::Bench
                && self.state.board.len() < self.state.level as usize
            {
                self.checkpoint();
                let unit = self.state.bench.remove(index);
                self.state.board.push(unit);
            } else {
                self.notify(
                    "Khu vực đích đã đầy. Dùng gợi ý đổi tướng hoặc dọn chỗ trước.".into(),
                    true,
                );
            }
        }
    }

    fn workspace(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        ui.heading("Bàn đấu của bạn");
        ui.label(RichText::new("Mỗi thay đổi sẽ cập nhật phân tích ở cột bên phải.").color(MUTED));
        ui.add_space(6.0);
        self.unit_section(ui, Destination::Board, "Đang ra sân");
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            let ts = engine::traits(&self.state.board, &self.data);
            if ts.is_empty() {
                ui.label(RichText::new("Chưa có tộc hệ").color(MUTED));
            }
            for t in ts {
                let text = format!(
                    "{} {}{}",
                    t.name,
                    t.count,
                    t.next.map(|n| format!("/{n}")).unwrap_or_default()
                );
                ui.label(RichText::new(text).size(14.0).color(if t.active > 0 {
                    ACCENT
                } else {
                    MUTED
                }))
                .on_hover_text(format!(
                    "Mốc đang kích hoạt: {}. Tướng trùng tên chỉ tính 1 lần.",
                    t.active
                ));
            }
        });
        ui.separator();
        self.unit_section(ui, Destination::Bench, "Hàng chờ");
        ui.add_space(10.0);
        self.unit_section(ui, Destination::Shop, "Cửa hàng hiện tại");
        ui.separator();
        ui.heading("Mảnh trang bị");
        ui.label(
            RichText::new("Chỉ nhập mảnh rời. MVP chưa tính đồ đã ghép hoặc đang gắn trên tướng.")
                .small()
                .color(MUTED),
        );
        let mut add = None;
        let mut subtract = None;
        let columns = if ui.available_width() >= 560.0 { 2 } else { 1 };
        egui::Grid::new("components")
            .num_columns(columns)
            .spacing([20.0, 8.0])
            .show(ui, |ui| {
                for (i, part) in Component::ALL.into_iter().enumerate() {
                    let count = self.state.components.iter().filter(|c| **c == part).count();
                    ui.horizontal(|ui| {
                        if ui.small_button("−").clicked() {
                            subtract = Some(part);
                        }
                        ui.label(
                            RichText::new(format!("{} × {count}", part.name()))
                                .color(if count > 0 { GOLD } else { MUTED }),
                        );
                        if ui.small_button("+").clicked() {
                            add = Some(part);
                        }
                    });
                    if (i + 1) % columns == 0 {
                        ui.end_row();
                    }
                }
            });
        if let Some(part) = add {
            if self.state.components.len() < 32 {
                self.checkpoint();
                self.state.components.push(part);
            }
        }
        if let Some(part) = subtract {
            if let Some(i) = self.state.components.iter().position(|p| *p == part) {
                self.checkpoint();
                self.state.components.remove(i);
            }
        }
        ui.separator();
        ui.heading("Lõi đã chọn");
        let chosen = self.state.selected_augments.clone();
        if chosen.is_empty() {
            ui.label(
                RichText::new("Chưa chọn lõi. Thêm lựa chọn ở tab Lõi nâng cấp.").color(MUTED),
            );
        }
        for (i, id) in chosen.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(&self.data.augment(id).name);
                if ui.small_button("Bỏ").clicked() {
                    self.checkpoint();
                    self.state.selected_augments.remove(i);
                }
            });
        }
        ui.add_space(12.0);
    }

    fn advice_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("advice")
            .exact_width(410.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.tab, 0, "Xoay bài");
                    ui.selectable_value(&mut self.tab, 1, "Lõi nâng cấp");
                    ui.selectable_value(&mut self.tab, 2, "Dữ liệu");
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt("advice_scroll")
                    .show(ui, |ui| match self.tab {
                        0 => self.comp_advice(ui),
                        1 => self.augment_advice(ui),
                        _ => self.data_settings(ui),
                    });
            });
    }

    fn comp_advice(&mut self, ui: &mut egui::Ui) {
        let econ = engine::economy(&self.state);
        card(ui, |ui| {
            ui.label(RichText::new("NHỊP ĐỘ TRẬN").small().color(ACCENT));
            ui.label(RichText::new(&econ.title).size(20.0).strong());
            for line in &econ.lines {
                ui.label(line);
            }
        });
        ui.add_space(10.0);
        ui.heading("Nâng cấp ngay trên bàn");
        ui.label(
            RichText::new("So sánh 1 bước · chưa tính kỹ năng, đồ gắn, vị trí hay đối thủ")
                .small()
                .color(MUTED),
        );
        let moves = engine::recommend_moves(&self.state, &self.data);
        if moves.is_empty() {
            ui.label(
                "Chưa thấy phương án tăng điểm rõ ràng. Thêm tướng hàng chờ/cửa hàng để so sánh.",
            );
        }
        for m in moves.iter().take(3) {
            card(ui, |ui| {
                ui.label(RichText::new(&m.title).strong().color(ACCENT));
                ui.label(&m.reason);
                if ui
                    .button("Áp dụng giả lập")
                    .on_hover_text("Chỉ sửa bàn nhập trong app. Không thao tác vào game.")
                    .clicked()
                {
                    match engine::apply_action(&self.state, &m.action, &self.data) {
                        Ok(next) => {
                            self.checkpoint();
                            self.state = next;
                            self.notify(
                                "Đã áp dụng vào bàn tập. Có thể hoàn tác; chưa lưu ra file.".into(),
                                false,
                            );
                        }
                        Err(e) => self.notify(e, true),
                    }
                }
            });
        }
        ui.add_space(10.0);
        ui.heading("Các hướng đội hình");
        ui.label(RichText::new("Điểm phù hợp / 100 · không phải tỉ lệ thắng").color(MUTED));
        for advice in engine::rank_comps(&self.state, &self.data) {
            let comp = self
                .data
                .comps
                .iter()
                .find(|c| c.id == advice.comp_id)
                .unwrap()
                .clone();
            card(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("{}  {}", comp.tier, comp.name))
                            .size(19.0)
                            .strong(),
                    );
                    ui.label(
                        RichText::new(format!("{:.0}/100", advice.score))
                            .color(ACCENT)
                            .strong(),
                    );
                });
                ui.add(
                    egui::ProgressBar::new(advice.score / 100.0)
                        .fill(ACCENT)
                        .desired_height(4.0),
                );
                ui.label(
                    RichText::new(format!(
                        "{} · cấp {} · carry {}",
                        style_name(&comp.style),
                        comp.target_level,
                        self.data.champion(&comp.carry).name
                    ))
                    .color(MUTED)
                    .small(),
                );
                for reason in &advice.reasons {
                    ui.label(reason);
                }
                if !advice.craftable.is_empty() {
                    ui.label(
                        RichText::new(format!(
                            "Ghép được: {}",
                            advice
                                .craftable
                                .iter()
                                .map(|i| self.data.item(i).name.clone())
                                .collect::<Vec<_>>()
                                .join(" · ")
                        ))
                        .color(GOLD),
                    );
                }
                egui::CollapsingHeader::new("Chi tiết khung bài & điểm").id_salt(&comp.id).show(ui, |ui| {
                    ui.label(format!("Đã có: {}", unit_names(&advice.owned, &self.data)));
                    ui.label(format!("Còn thiếu: {}", unit_names(&advice.missing, &self.data)));
                    ui.label(format!("Tướng {:.1}/30 · Đồ {:.1}/25 · Lõi {:.1}/10 · Kinh tế {:.1}/10 · Tier {:.1}/15 · Ít tranh {:.1}/10", advice.units_score, advice.items_score, advice.augment_score, advice.economy_score, advice.meta_score, advice.contest_score));
                    ui.label(&comp.notes);
                    ui.label(RichText::new(format!("Nguồn: {}", comp.source)).small().color(MUTED));
                });
                let mut contested = self.state.contested_comps.contains(&comp.id);
                if ui
                    .checkbox(&mut contested, "Lobby đang tranh bài này")
                    .changed()
                {
                    self.checkpoint();
                    if contested {
                        self.state.contested_comps.push(comp.id.clone());
                    } else {
                        self.state.contested_comps.retain(|id| id != &comp.id);
                    }
                }
            });
        }
    }

    fn augment_advice(&mut self, ui: &mut egui::Ui) {
        ui.heading("So sánh lõi đang được mời");
        ui.label("Đánh dấu tối đa 3 lõi xuất hiện trong game. Tier là đánh giá từ bộ dữ liệu; thứ tự phù hợp còn xét đồ, bài, máu và nhịp trận.");
        if self.data.demo {
            ui.label(
                RichText::new(
                    "Tên và tier dưới đây là ví dụ, không phải danh sách lõi của patch hiện tại.",
                )
                .color(GOLD),
            );
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.augment_search)
                .hint_text("Tìm lõi theo tên hoặc ID...")
                .desired_width(f32::INFINITY),
        );
        ui.label(
            RichText::new(
                "Tier giữ nguyên từ nguồn. Nhóm kinh tế/chiến đấu được phân loại từ mô tả.",
            )
            .small()
            .color(MUTED),
        );
        let query = self.augment_search.to_lowercase();
        let augments: Vec<_> = self
            .data
            .augments
            .iter()
            .filter(|a| {
                a.name.to_lowercase().contains(&query) || a.id.to_lowercase().contains(&query)
            })
            .cloned()
            .collect();
        egui::ScrollArea::vertical()
            .id_salt("augment_catalog")
            .max_height(240.0)
            .show(ui, |ui| {
                for a in &augments {
                    let mut selected = self.state.offered_augments.contains(&a.id);
                    let disabled = self.state.selected_augments.contains(&a.id);
                    if ui
                        .add_enabled(
                            !disabled,
                            egui::Checkbox::new(&mut selected, format!("{} · {}", a.tier, a.name)),
                        )
                        .changed()
                    {
                        if selected && self.state.offered_augments.len() >= 3 {
                            self.notify("Chỉ so sánh tối đa 3 lõi cùng lúc.".into(), true);
                        } else {
                            self.checkpoint();
                            if selected {
                                self.state.offered_augments.push(a.id.clone());
                            } else {
                                self.state.offered_augments.retain(|id| id != &a.id);
                            }
                        }
                    }
                }
            });
        ui.separator();
        let ranked = engine::rank_augments(&self.state, &self.data);
        if ranked.is_empty() {
            ui.label(RichText::new("Chọn các lõi phía trên để xem so sánh.").color(MUTED));
        }
        for (i, advice) in ranked.iter().enumerate() {
            let a = self.data.augment(&advice.id).clone();
            card(ui, |ui| {
                if i == 0 {
                    ui.label(
                        RichText::new("PHÙ HỢP NHẤT TRONG CÁC LỰA CHỌN")
                            .small()
                            .color(ACCENT),
                    );
                }
                ui.label(
                    RichText::new(format!("{} · {}", a.tier, a.name))
                        .size(19.0)
                        .strong(),
                );
                ui.label(format!("Điểm phù hợp {:.0}/100", advice.score));
                ui.label(&a.description);
                for reason in &advice.reasons {
                    ui.label(reason);
                }
                ui.label(
                    RichText::new(format!("Nguồn: {}", a.source))
                        .small()
                        .color(MUTED),
                );
                if ui
                    .add_enabled(
                        self.state.selected_augments.len() < 3,
                        egui::Button::new("Ghi nhận đã chọn lõi này"),
                    )
                    .clicked()
                {
                    self.checkpoint();
                    self.state.selected_augments.push(a.id.clone());
                    self.state.offered_augments.clear();
                    self.notify(
                        format!(
                            "Đã ghi nhận {}. Nhập lại các lõi ở lần chọn tiếp theo.",
                            a.name
                        ),
                        false,
                    );
                }
            });
        }
    }

    fn data_settings(&mut self, ui: &mut egui::Ui) {
        ui.heading("Dữ liệu & bản lưu");
        ui.label(&self.online.status);
        if ui
            .add_enabled(!self.online.busy, egui::Button::new("Cập nhật online ngay"))
            .clicked()
        {
            self.refresh_online(&ui.ctx().clone());
        }
        ui.label(RichText::new("Tự kiểm tra khi mở app và mỗi giờ. Máy chủ cache nguồn tối đa 30 phút; mất mạng giữ bản gần nhất.").small().color(MUTED));
        if let Some(data) = &self.pending_data {
            ui.label(
                RichText::new(format!(
                    "Có {} · {}. Nạp sẽ tạo bàn trống; hãy lưu trận hiện tại trước nếu cần.",
                    data.set, data.patch
                ))
                .color(GOLD),
            );
            if ui.button("Nạp bản mới và tạo bàn trống").clicked() {
                let data = self.pending_data.take().unwrap();
                self.state = GameState::empty(&data);
                self.data = data;
                self.history.clear();
                self.notify(
                    "Đã nạp phiên bản mới, tạo bàn trống để tránh trộn patch.".into(),
                    false,
                );
            }
        }
        ui.separator();
        card(ui, |ui| {
            ui.label(RichText::new(&self.data.set).strong().color(ACCENT));
            ui.label(format!(
                "Patch: {} · Lần lấy dữ liệu (UTC): {}",
                self.data.patch, self.data.updated_at
            ));
            ui.label(&self.data.notes);
        });
        ui.add_space(8.0);
        ui.label(RichText::new("Nạp bộ dữ liệu JSON").strong());
        ui.label("Dùng data/demo.json làm mẫu schema. Nạp bộ dữ liệu mới sẽ tạo bàn trống để tránh trộn set/patch.");
        #[cfg(not(target_arch = "wasm32"))]
        ui.add(
            egui::TextEdit::singleline(&mut self.dataset_path)
                .hint_text("C:\\TFT\\patch.json")
                .desired_width(f32::INFINITY),
        );
        #[cfg(target_arch = "wasm32")]
        {
            ui.label("Dán nội dung file JSON vào ô bên dưới:");
            ui.add(
                egui::TextEdit::multiline(&mut self.dataset_path)
                    .hint_text("{ \"schema_version\": 1, ... }")
                    .desired_rows(6)
                    .desired_width(f32::INFINITY),
            );
        }
        if ui.button("Kiểm tra & nạp dữ liệu").clicked() {
            #[cfg(not(target_arch = "wasm32"))]
            let imported = storage::load_dataset(Path::new(self.dataset_path.trim()));
            #[cfg(target_arch = "wasm32")]
            let imported = storage::parse_dataset(&self.dataset_path);
            match imported {
                Ok(d) => {
                    self.state = GameState::empty(&d);
                    self.data = d;
                    self.history.clear();
                    self.notify(
                        "Đã kiểm tra và nạp bộ dữ liệu. Bàn mới dùng đúng set/patch vừa nạp."
                            .into(),
                        false,
                    );
                }
                Err(e) => self.notify(format!("Giữ nguyên dữ liệu cũ. {e}"), true),
            }
        }
        ui.separator();
        #[cfg(not(target_arch = "wasm32"))]
        ui.label(RichText::new("Đường dẫn bản lưu trận").strong());
        #[cfg(not(target_arch = "wasm32"))]
        ui.add(egui::TextEdit::singleline(&mut self.state_path).desired_width(f32::INFINITY));
        #[cfg(target_arch = "wasm32")]
        ui.label("Bản lưu được giữ trong trình duyệt hiện tại. Bấm Lưu trận để lưu cả bàn và bộ dữ liệu đang dùng.");
        if ui.button("Mở bản lưu").clicked() {
            match storage::load_state(Path::new(self.state_path.trim()), &self.data) {
                Ok(state) => {
                    self.checkpoint();
                    self.state = state;
                    self.notify("Đã mở bản lưu hợp lệ.".into(), false);
                }
                Err(e) => self.notify(e, true),
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        ui.label(RichText::new("Chỉ lưu khi bấm Lưu trận. Dữ liệu JSON tùy chỉnh cần được nạp lại trước khi mở trận cùng set/patch.").small().color(MUTED));
        ui.separator();
        ui.heading("Nguồn tham khảo");
        for source in &self.data.sources {
            ui.hyperlink_to(&source.name, &source.url);
            ui.label(RichText::new(&source.status).small().color(MUTED));
        }
        ui.separator();
        ui.label("App tự tải metadata và đánh giá nguồn theo patch. Bản hiện tại vẫn nhập trận thủ công; chưa nhận diện màn hình, mô phỏng giao tranh hoặc điều khiển game.");
        ui.hyperlink_to(
            "Chính sách ứng dụng TFT của Riot",
            "https://developer.riotgames.com/docs/tft#game-policy",
        );
    }
}

impl eframe::App for FlexApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_online(ctx);
        self.header(ctx);
        self.sidebar(ctx);
        self.advice_panel(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("board_scroll")
                .show(ui, |ui| self.workspace(ui));
        });
    }
}

fn card(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(CARD)
        .inner_margin(12.0)
        .corner_radius(8.0)
        .show(ui, |ui| {
            ui.set_width((ui.available_width() - 2.0).max(100.0));
            content(ui);
        });
}

fn cost_color(cost: u8) -> Color32 {
    match cost {
        1 => MUTED,
        2 => Color32::from_rgb(95, 203, 147),
        3 => Color32::from_rgb(101, 165, 255),
        4 => Color32::from_rgb(199, 143, 249),
        _ => GOLD,
    }
}

fn role_name(role: Role) -> &'static str {
    match role {
        Role::Tank => "Chống chịu",
        Role::Ad => "Vật lý",
        Role::Ap => "Phép",
        Role::Support => "Hỗ trợ",
    }
}

fn style_name(style: &str) -> &'static str {
    match style {
        "reroll" => "Reroll",
        "fast_9" => "Fast 9",
        _ => "Fast 8",
    }
}

fn unit_names(ids: &[String], d: &Dataset) -> String {
    if ids.is_empty() {
        "Chưa có".into()
    } else {
        ids.iter()
            .map(|id| d.champion(id).name.clone())
            .collect::<Vec<_>>()
            .join(", ")
    }
}
