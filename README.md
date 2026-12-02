# Flex TFT

App desktop **Rust + egui** cho Windows 10/11 và bản web dùng chung engine Rust/WebAssembly. Nhập tướng trên bàn, hàng chờ, shop, đồ và lõi để so sánh hướng bài, đổi tướng và kế hoạch kinh tế.

**Dữ liệu mặc định hiện là Set 19, patch 19.1**, lấy từ endpoint công khai TFT Flex ngày 02/12/2026: 94 mục tướng/biến thể, 47 tộc hệ, 36 công thức đồ cơ bản, 349 lõi và 10 khung đội hình. Tier là đánh giá của nguồn; điểm app tính không phải xác suất thắng. File `data/demo.json` Set 13 chỉ còn phục vụ kiểm thử dữ liệu mẫu.

## Chạy thử

- Web công khai: <https://flex-tft-browser-demo.jocundbrook257.chatgpt.site> — không cần đăng nhập.
- Windows portable: giải nén `dist/FlexTFT-Windows-x64.zip`, mở `FlexTFT/flex-tft.exe`.
- Bản HTML độc lập: mở `dist/FlexTFT-browser.html` bằng Chrome/Edge. File có sẵn app và snapshot; khi có mạng vẫn kiểm tra API cập nhật.

`dist/` là sản phẩm build, không được Git theo dõi. Khi kéo code về máy khác, tự build hoặc lấy artifact `FlexTFT-Windows-x64` của GitHub Actions. Bản Windows được biên dịch chéo từ Linux; chưa được chạy trực tiếp trên Windows thật. File chưa ký số nên Windows có thể yêu cầu xác nhận khi tải về.

## Tự build trên Windows

Cài [Rust](https://rustup.rs/) với toolchain MSVC, Visual Studio Build Tools (Desktop development with C++) và Windows SDK. Trong PowerShell tại thư mục repo:

```powershell
cargo run --locked
```

Mở sẵn tình huống ví dụ theo bộ dữ liệu hiện tại:

```powershell
cargo run --locked -- --demo
```

Build portable:

```powershell
cargo build --release --locked
```

Executable ở `target/release/flex-tft.exe`. Không cần Node.js để chạy hoặc build desktop. Workflow `.github/workflows/windows.yml` chạy các test Rust, test adapter, build trên Windows và tạo artifact khi được GitHub thực thi.

## Cập nhật online

App kiểm tra khi mở và mỗi giờ trong lúc đang chạy. Tab **Dữ liệu** có nút **Cập nhật online ngay** và trạng thái nguồn. Máy chủ có cache tối đa 30 phút, gộp các yêu cầu đồng thời, giới hạn số request tới nguồn và lưu bản hợp lệ gần nhất. Khi nguồn lỗi hoặc mất mạng, dùng snapshot/cache và hiển thị trạng thái dự phòng; không đổi thời gian lấy dữ liệu thành thời gian giả.

Cơ chế cập nhật:

1. Máy chủ đọc cấu hình Set 19 và patch hiện tại của TFT Flex.
2. Tải bốn danh mục tướng, đồ, hệ, lõi cùng patch; đọc các khung bài công khai trên trang meta.
3. Bỏ qua bài/nội dung bị khóa hoặc khác patch. Chỉ nhận board và đồ tham chiếu tới danh mục hợp lệ.
4. Kiểm tra lại patch sau khi tải để tránh trộn hai phiên bản.
5. App kiểm tra schema/ID rồi lưu cache. Từ chối dữ liệu cũ hơn bản hiện có.

Cập nhật cùng patch giữ nguyên bàn nếu các ID vẫn hợp lệ. Khác patch/ID sẽ chờ ở tab **Dữ liệu**; nút **Nạp bản mới và tạo bàn trống** cho phép chọn lúc chuyển. Không tự xóa bàn đang chơi. Bản lưu Set 13 cũ vẫn được giữ trong file/trình duyệt; phiên bản mới mặc định dùng Set 19 và không chuyển tướng giữa hai set.

Cache desktop ở `%APPDATA%\FlexTFT\dataset-cache.json`. Trên web, cache và bản lưu nằm trong localStorage của trình duyệt hiện tại; không gửi bàn đấu lên server, không đồng bộ giữa các máy. HTTPS tới API được dùng để lấy dữ liệu công khai.

## Nguồn dữ liệu

Adapter hiện hoạt động với các endpoint **công khai, không có token** mà frontend [TFT Flex](https://tftflex.com/vi) sử dụng:

```text
GET /api/our-meta
GET /api/latest-patch-by-set/set-19
GET /api/all-champions-by-patch/{version}
GET /api/all-items-by-patch/{version}
GET /api/all-traits-by-patch/{version}
GET /api/all-augments-by-patch/{version}
GET /api/find-post-by-slug/{public_slug}
```

`{version}` là chuỗi như `19.1`, không phải ID bản ghi. App không gọi API quản trị, không dùng tài khoản, không xử lý nội dung guide bị khóa. Đây là API frontend không có cam kết ổn định; khi đổi schema/không còn truy cập được, adapter giữ bản gần nhất.

Bảng tier lõi đọc từ dữ liệu curation được trả công khai cùng bài, giữ nguyên **S/A+/A/B+/B/C/D**. Có 347/349 lõi được nguồn đánh giá trong snapshot đầu; hai lõi còn lại có tier `?`, không được tự gán tier. Nhóm kinh tế/AD/AP/chiến đấu được app phân loại từ mô tả, là heuristic độc lập với tier nguồn.

[TFT Flow](https://tftflow.com/) cũng đọc được các file danh mục và đội hình Set 19 dưới dạng `Object.assign(window.…, {JSON})` trong JavaScript công khai. Đã khảo sát và đối chiếu; adapter hiện dùng TFT Flex để có tiếng Việt và giữ thống nhất nguồn/patch. Không thực thi JavaScript tải từ nguồn trong crawler.

JSON `latest` và `pbe` của [CommunityDragon](https://raw.communitydragon.org/latest/cdragon/tft/) được kiểm tra ngày 02/12/2026 chưa có Set 19, nên không dùng để dựng snapshot này. [Riot Data Dragon](https://developer.riotgames.com/docs/tft#data-dragon) là metadata, không cung cấp tier meta cho app. MetaTFT/LoLCHESS/Blitz/TFT Academy chưa có adapter hoạt động trong repo này; không được ghi là đã đồng bộ.

API nguồn ghi patch `19.1` là live (`is_pbe: false`), nhưng một số URL asset/metadata vẫn mang nhãn PBE. App hiển thị điểm này trong ghi chú; chưa xác minh thông số bằng client game thực tế.

## Cách nhập trận

1. Nhập vòng, cấp, máu, vàng, chuỗi. Chuỗi âm là thua, dương là thắng.
2. Chọn **Bàn**, **Chờ**, **Shop**, rồi thêm tướng; nhập sao bằng `+`/`−`. Việc nhập không trừ vàng.
3. Nhập các mảnh đồ chưa ghép. MVP chưa tính đồ đã ghép/đang gắn, ấn và đồ đặc biệt như tài nguyên sở hữu. Hai biến thể Akali được ghi riêng; di chuột vào tên tướng để xem điều kiện mở khóa nếu có.
4. Tab **Lõi nâng cấp** có tìm kiếm tên/ID; chọn tối đa ba lõi đang được mời rồi ghi nhận lựa chọn.
5. Xem các hướng bài, đồ ghép được, khả năng đổi tướng và đánh dấu bài bị tranh.
6. **Áp dụng giả lập** sửa bàn trong app, trừ vàng mua shop và cất tướng bị thay vào hàng chờ; không điều khiển game.
7. **Lưu trận** mới ghi bản lưu; app không tự lưu sửa đổi chưa lưu. **Hoàn tác** giữ tối đa 30 thay đổi.

## Giới hạn điểm tư vấn

Điểm đội hình tối đa 100: tướng đã có 30, đồ ghép được 25, lõi phù hợp 10, kinh tế 10, tier nguồn 15, không bị tranh 10. Không tính tướng shop là đã sở hữu; mỗi mảnh đồ chỉ dùng một lần trong tổ hợp ghép đồ. Tier `?` được 0 điểm tier.

So sánh thay tướng dùng giá, sao, mốc hệ và cân bằng tuyến trước/sát thương. Đây không phải mô phỏng kỹ năng, đồ gắn, vị trí, đối thủ hoặc xác suất roll. Hướng reroll/lên cấp của các khung nhập được suy ra từ carry/cấp, không sao chép nguyên hướng dẫn chiến thuật của nguồn. Các khung nguồn có ấn/đồ đặc biệt được cảnh báo để người chơi kiểm tra điều kiện.

Bản hiện tại vẫn nhập thủ công, chưa OCR, đọc client, overlay, ghép sao tự động hoặc thao tác trong game. Khi phát triển tích hợp game, đối chiếu [chính sách TFT của Riot](https://developer.riotgames.com/docs/tft#game-policy) và đăng ký sản phẩm theo yêu cầu của nền tảng.

## Phát triển và kiểm thử

```sh
cargo test --locked
cargo check --all-targets --locked
cargo fmt --all -- --check
node tests/providers.test.mjs
```

Test adapter dùng fixture công khai đã rút gọn, không gọi mạng. Để tự làm mới snapshot trước khi build, cần Node.js 22+ và mạng:

```sh
node scripts/sync-data.mjs
```

Build web cần `wasm32-unknown-unknown`, `wasm-bindgen-cli` đúng phiên bản `0.2.130` trong Cargo.lock và Node.js:

```sh
bash scripts/build-browser.sh
node scripts/build-site.mjs
```

`browser-preview/web/` chứa shell và WASM. `browser-preview/server/` chứa adapter/cache dùng chung cho Node CLI và Worker. Script build Site đóng gói Worker ESM vào `browser-preview/dist/server/index.js`, giữ nguyên Site ID và audience; web/API dùng cùng origin. API trả CORS cho desktop và file HTML độc lập. `node scripts/preview-site.mjs` chạy bản Worker cục bộ tại `http://127.0.0.1:8765` để QA.

App nhúng DejaVu Sans để hiển thị tiếng Việt. Khi phân phối executable, kèm `assets/DejaVuSans-LICENSE.txt`.
