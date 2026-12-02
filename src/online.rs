use crate::{data::parse_dataset, model::Dataset};
use std::sync::{Arc, Mutex};

pub const DATA_URL: &str = "https://flex-tft-browser-demo.jocundbrook257.chatgpt.site/api/dataset";

fn dataset_url() -> String {
    #[cfg(target_arch = "wasm32")]
    if let Some(window) = web_sys::window() {
        if let Ok(origin) = window.location().origin() {
            if origin.starts_with("https://") || origin.starts_with("http://") {
                return format!("{origin}/api/dataset");
            }
        }
    }
    DATA_URL.into()
}

pub struct OnlinePayload {
    pub data: Dataset,
    pub source_status: String,
}

pub struct OnlineUpdate {
    result: Arc<Mutex<Option<Result<OnlinePayload, String>>>>,
    pub busy: bool,
    pub status: String,
}

impl Default for OnlineUpdate {
    fn default() -> Self {
        Self {
            result: Arc::new(Mutex::new(None)),
            busy: false,
            status: "Chưa kiểm tra bản cập nhật online".into(),
        }
    }
}

impl OnlineUpdate {
    pub fn start(&mut self, repaint: impl Fn() + Send + 'static) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.status = "Đang kiểm tra dữ liệu Set 19 từ nguồn công khai…".into();
        let result = self.result.clone();
        ehttp::fetch(ehttp::Request::get(dataset_url()), move |response| {
            let value = response
                .map_err(|e| format!("Không kết nối được máy chủ dữ liệu: {e}"))
                .and_then(|r| {
                    if !r.ok {
                        return Err(format!(
                            "Máy chủ dữ liệu trả HTTP {}. Giữ bản gần nhất.",
                            r.status
                        ));
                    }
                    let text = r.text().ok_or("Phản hồi dữ liệu không phải UTF-8")?;
                    let data = parse_dataset(text)?;
                    if data.demo || data.set != "Set 19" || !data.patch.starts_with("19.") {
                        return Err(
                            "Phản hồi không phải dữ liệu live Set 19. Giữ bản gần nhất.".into()
                        );
                    }
                    let source_status = match r.headers.get("x-flextft-data-status") {
                        Some("live") => "nguồn vừa tải trực tiếp",
                        Some("cache") => "cache máy chủ, tối đa 30 phút",
                        _ => "snapshot dự phòng; nguồn chưa cập nhật được",
                    }
                    .to_string();
                    Ok(OnlinePayload {
                        data,
                        source_status,
                    })
                });
            if let Ok(mut slot) = result.lock() {
                *slot = Some(value);
            }
            repaint();
        });
    }

    pub fn take(&mut self) -> Option<Result<OnlinePayload, String>> {
        let result = self.result.lock().ok()?.take();
        if result.is_some() {
            self.busy = false;
        }
        result
    }
}
