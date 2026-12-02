# Flex TFT

Ứng dụng desktop viết bằng **Rust + egui**, hướng tới Windows 10/11 x64. Nhập tình trạng trận để luyện xoay bài, so sánh lõi và cân nhắc giữ máu hoặc tích kinh tế.

Bản build trong workspace: `dist/FlexTFT-Windows-x64.zip`. Đã chạy 21 kiểm thử, kiểm tra biên dịch tất cả target của host và build release cho `x86_64-pc-windows-gnu`. Đã mở giao diện trên Linux/WSLg để kiểm tra tiếng Việt và bố cục; chưa chạy executable trên Windows thật. Thư mục `dist/` là sản phẩm build được bỏ qua bởi Git.

**Đây là bản MVP chạy với dữ liệu minh họa Set 13, không phải công cụ meta hiện tại.** Các website tham khảo chưa được kết nối API. Tier, khung bài và tên lõi ví dụ trong `data/demo.json` là nội dung biên soạn để thử engine, không phải số liệu lấy từ các website đó.

## Chạy trên Windows

Nếu có gói `FlexTFT-Windows-x64`, giải nén và mở `flex-tft.exe`. App không cần Node.js, trình duyệt hay tài khoản Riot. Bộ dữ liệu ví dụ được nhúng sẵn trong executable.

Để tự build:

1. Cài Rust từ <https://rustup.rs/>, chọn toolchain MSVC mặc định.
2. Cài Visual Studio Build Tools với workload **Desktop development with C++** và Windows SDK.
3. Trong PowerShell tại thư mục dự án:

```powershell
cargo run --locked
```

Mở sẵn tình huống ví dụ:

```powershell
cargo run --locked -- --demo
```

Build bản portable:

```powershell
cargo build --release --locked
```

File kết quả: `target/release/flex-tft.exe`. Workflow `.github/workflows/windows.yml` kiểm thử, build trên Windows và tạo artifact `FlexTFT-Windows-x64` khi repo được đẩy lên GitHub. Workflow chưa được chạy chỉ bằng việc có file cấu hình trong repo.

## Cách dùng

1. Bấm **Mở ví dụ**, hoặc **Trận mới** để nhập từ đầu.
2. Nhập vòng, cấp, máu, vàng, chuỗi. Chuỗi âm là thua; dương là thắng.
3. Chọn khu vực **Bàn**, **Chờ** hoặc **Shop** rồi thêm tướng. Dùng `+`/`−` trên thẻ để nhập số sao thực tế. Thao tác nhập dữ liệu không mua/bán tướng và không thay đổi vàng.
4. Nhập các mảnh đồ **chưa ghép** bằng nút `+`/`−`.
5. Tab **Lõi nâng cấp**: đánh dấu tối đa 3 lõi được mời, so sánh rồi ghi nhận lõi đã chọn.
6. Tab **Xoay bài**: xem kế hoạch kinh tế, phương án đổi tướng và các hướng đội hình. Đánh dấu bài bị tranh nếu bạn quan sát thấy trong lobby.
7. **Áp dụng giả lập** cập nhật bàn trong app: mua tướng shop sẽ trừ vàng và cất tướng bị thay vào hàng chờ; đổi tướng chờ sẽ hoán đổi hai ô. Không điều khiển game. **Hoàn tác** giữ tối đa 30 thay đổi.
8. Bấm **Lưu trận**. Bản lưu mặc định ở `%APPDATA%\FlexTFT\session.json`. Tab **Dữ liệu** cho phép đổi đường dẫn và mở bản lưu khác. Chỉ thao tác lưu mới ghi file; đóng app không tự lưu các sửa đổi chưa lưu.

## Engine chấm điểm

Điểm phù hợp đội hình tối đa 100:

| Tiêu chí | Điểm tối đa | Ý nghĩa |
| --- | ---: | --- |
| Tướng đã có | 30 | Tướng duy nhất trên bàn và hàng chờ thuộc khung bài |
| Đồ carry ghép được | 25 | Tìm tổ hợp công thức khả thi, mỗi mảnh chỉ dùng một lần |
| Lõi đã chọn | 10 | Tỷ lệ lõi có tag khớp hướng bài; chưa chọn lõi thì 0 điểm |
| Kinh tế | 10 | Cấp mục tiêu, kiểu reroll/lên cấp, máu và vàng |
| Tier của dữ liệu | 15 | S/A/B/C tương ứng 15/12/9/6 điểm |
| Mức tranh bài | 10 | Trừ 10 điểm nếu người dùng đánh dấu bị tranh |

Tướng trong shop chỉ là khả năng mua, không được tính là sở hữu. Điểm **không phải win rate**, không phải kết quả mô phỏng giao tranh. Khi đầu vào trống, thứ tự chủ yếu do tier và kinh tế; app sẽ nhắc thiếu dữ liệu.

Gợi ý thay tướng so sánh một bước từ hàng chờ/shop bằng điểm sức mạnh ước lượng: giá tướng, hệ số sao, mốc tộc hệ và sự cân bằng chống chịu/sát thương. Chỉ hiện thay đổi làm tăng điểm và hợp lệ theo cấp, tiền, số ô. Tướng trùng tên không nhân đôi số lượng tộc hệ. Không tự động đề xuất phá bàn để thua vì chưa biết đối thủ.

Lõi được so sánh theo tier dữ liệu, khả năng khớp một hướng bài, kinh tế đầu trận và nhu cầu sức mạnh/sống sót. Tier S không mặc định thắng mọi lựa chọn trong mọi tình huống.

## Dữ liệu theo patch

`data/demo.json` là mẫu đầy đủ của schema phiên bản 1. Có thể sao chép và biên soạn bộ dữ liệu mới rồi nạp tại tab **Dữ liệu**. Không cần biên dịch lại app để nạp JSON bên ngoài.

Các trường chính:

- `set`, `patch`, `updated_at`, `demo`, `notes`: phiên bản và mức độ hoàn thiện của dữ liệu. `updated_at` là ngày biên soạn, không phải bằng chứng đã đồng bộ nguồn.
- `sources`: tên, URL và trạng thái nguồn; chỉ liệt kê URL không có nghĩa đã lấy được dữ liệu từ nguồn đó.
- `champions`: ID, tên, giá 1–5, role (`tank`, `ad`, `ap`, `support`), ID tộc hệ.
- `traits`: ID, tên và các mốc tăng dần. Engine có xử lý riêng Sứ Giả của Set 13 tại ID `emissary`; các hệ có điều kiện đặc biệt khác cần mở rộng engine.
- `items`: ID, tên, đúng hai mảnh thành phần (`sword`, `bow`, `rod`, `tear`, `vest`, `cloak`, `belt`, `glove`).
- `augments`: ID, tên, tier S/A/B/C, mô tả, tag và nguồn đánh giá.
- `comps`: ID, tên, tier, kiểu `reroll`/`fast_8`/`fast_9`, cấp mục tiêu, carry thuộc khung, tướng, 1–3 đồ carry, tag lõi, ghi chú và nguồn.

App kiểm tra ID trùng, tham chiếu không tồn tại, mốc hệ, phạm vi dữ liệu và kích thước JSON tối đa 4 MB trước khi nạp. Nạp dữ liệu lỗi giữ nguyên bàn hiện tại. Nạp thành công tạo bàn mới; bản lưu khác set/patch sẽ bị từ chối. Với dữ liệu tùy chỉnh, mỗi lần mở app cần nạp lại JSON đó trước khi mở bản lưu tương ứng.

## Nguồn và hướng tích hợp

Các nguồn người dùng yêu cầu đã được khảo sát và đưa vào danh mục tham khảo:

- [TFT Flex](https://tftflex.com/vi): khung bài và cách chọn hướng.
- [LoLCHESS](https://lolchess.gg/?hl=en-us): tra tướng, đồ, tộc hệ và đội hình.
- [TFT Flow](https://tftflow.com/): các điều kiện chọn hướng bài.
- [MetaTFT](https://www.metatft.com/): tham khảo thống kê khi có nguồn dữ liệu truy cập được và phù hợp.
- [Blitz](https://blitz.gg/tft/comps): hướng dẫn đội hình.
- [TFT Academy](https://tftacademy.com/tierlist/comps): tier và hướng dẫn biên soạn.

Chưa có adapter tải dữ liệu từ sáu nguồn này. Tách dữ liệu tĩnh tướng/đồ/tộc hệ và đánh giá meta: Riot Data Dragon cung cấp metadata; tier, điều kiện xoay bài và đánh giá lõi cần nguồn biên soạn/nguồn thống kê có quyền sử dụng. Mỗi bản nhập nên cố định cùng set, patch và ngày cập nhật, kiểm chứng trước khi bỏ cờ `demo`.

[Chính sách TFT của Riot](https://developer.riotgames.com/docs/tft#game-policy) phân biệt dữ liệu tra cứu với chỉ dẫn thay đổi theo hoạt động trong trận. Bản này là bàn tập nhập tay, chưa có tích hợp game. Nếu phát triển thành overlay tư vấn trực tiếp, cần đối chiếu chính sách và đăng ký sản phẩm với Riot trước khi phát hành; việc nhập thủ công không tự động giải quyết yêu cầu đó.

## Phạm vi hiện tại

Đã có giao diện desktop tiếng Việt, nhập bàn/hàng chờ/shop và số sao, mảnh đồ, chọn lõi, xếp hạng hướng bài, đổi tướng giả lập, kế hoạch kinh tế, đánh dấu tranh bài, hoàn tác và lưu/mở JSON.

Chưa có dữ liệu meta thật của patch hiện tại, tự đồng bộ, OCR, overlay, đọc client, ghép sao tự động, vật phẩm đã ghép/đang gắn, ấn/đồ đặc biệt, vị trí bàn, đánh giá kỹ năng riêng từng tướng, mô phỏng đối thủ hoặc xác suất roll. Nút tăng sao dùng để nhập thực trạng, không mô phỏng việc tiêu thụ bản sao.

## Cấu trúc và kiểm thử

```text
src/model.rs       Schema dữ liệu và trạng thái trận
src/data.rs        Dữ liệu nhúng, kiểm tra schema và tính nhất quán
src/engine.rs      Chấm bài, ghép đồ, lõi, đổi tướng và kinh tế
src/storage.rs     Đọc/ghi JSON, giới hạn file, bản ghi tạm và backup
src/ui.rs          Giao diện egui
src/main.rs        Điểm vào desktop
data/demo.json     Bộ dữ liệu minh họa có thể thay thế
tests/advisor.rs   Kiểm thử các quy tắc tư vấn và lưu trữ
```

```sh
cargo test --no-default-features --locked
cargo check --all-targets --locked
cargo fmt --all -- --check
```

Trên Linux cần môi trường đồ họa, thư viện X11, OpenGL và xkbcommon để mở cửa sổ. Phần engine có thể kiểm thử không cần GUI bằng `--no-default-features`.

App nhúng DejaVu Sans để hiển thị tiếng Việt nhất quán; giấy phép font nằm ở `assets/DejaVuSans-LICENSE.txt`. Khi phân phối executable, kèm thông báo giấy phép font như trong gói portable.
