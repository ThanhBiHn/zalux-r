# Zali

Zali là ứng dụng nhắn tin và gọi điện trên máy tính, viết bằng Rust và GPUI, dựa trên mã nguồn [Zalux](https://github.com/ThanhBiHn/zalux-r). Zali là dự án độc lập của cộng đồng và không liên kết với VNG hay Zalo.

## Điểm nổi bật

- **Nhẹ gánh tài nguyên, không đánh đổi trải nghiệm:** Khoảng **~270 MB RAM** ngay cả với kho lịch sử & media lớn (nhẹ hơn ~6× so với mức 1.5–1.8 GB ở app gốc hay wrapper Electron), giao diện chỉn chu cả theme **Sáng**, **Tối** và **Theo hệ thống**.
- **Nghe gọi đầy đủ 1:1 & họp nhóm:** Engine gọi thoại/video viết thuần Rust (Opus, H.264, SRTP/Zavi SFU) hỗ trợ gọi 1:1, họp nhóm, **chia sẻ màn hình**, âm thanh trực tiếp qua hệ thống (PipeWire / WASAPI / CoreAudio) và khung trả lời nhanh ngay khi từ chối cuộc gọi.
- **Nhắn tin & làm việc trọn vẹn:** Định dạng văn bản phong phú (`Aa` / ZStyle, dán HTML/Markdown giữ định dạng), gom cụm ảnh/video + **Lightbox** toàn màn hình (thu phóng, xoay, dải thumbnail), gửi/tải tệp dung lượng lớn, sticker động, bộ emoji đầy đủ, **bình chọn nhóm (Poll)** hỗ trợ nhân bản nhanh bình chọn lặp lại, nhắc hẹn, thẻ OA/VietQR.
- **Quyền riêng tư & dữ liệu tại chỗ:**
  - Chặn gửi trạng thái *Đang soạn tin*, *Đã nhận*, *Đã xem*.
  - Lưu lại **tin nhắn đã thu hồi** và thùng rác ngay trên thanh điều hướng.
  - Ẩn hội thoại bảo vệ bằng **mã PIN 4 số (Argon2id)**, mở khóa trực tiếp từ ô tìm kiếm.
  - Mã hóa cục bộ bằng **SQLCipher AES-256** kết hợp khóa chủ lưu trong **OS Keyring** (Secret Service / Windows Credential Manager / Apple Keychain), tìm kiếm ngoại tuyến **FTS5 tiếng Việt không dấu < 50 ms**.
- **Bộ tiện ích:**
  - **Quản lý dữ liệu & dung lượng:** Phân tách rõ tệp hội thoại, cache ảnh xem trước và cơ sở dữ liệu tin nhắn; dọn sạch bộ đệm không mất lịch sử.
  - **Quản lý bạn bè & tương tác:** Lọc bạn bè 0 tin nhắn / ít tương tác / theo nhãn để dọn gọn danh bạ.
  - **Đồng bộ lịch sử từ điện thoại:** Quy trình 3 bước rõ ràng, đồng bộ hàng trăm hội thoại trong một phiên.

---

## Cấu trúc dự án

```text
src/                       Giao diện GPUI, AppStore, tích hợp hệ thống & auto-updater
  src/main.rs              Khởi chạy GPUI + Tokio, quản lý cửa sổ chính & cửa sổ gọi
  src/app/                 AppStore, event pump realtime, actions (chat/social/media/call/updater)
  src/ui/                  Thành phần giao diện thuần GPUI (rail, sidebar, chat, composer, settings…)
  src/system/              System tray, dock badge, thông báo, âm thanh, window_state, updater
crates/
  crates/zalo-core/        Giao thức lõi: login QR, mã hóa, HTTP envelope, WS, sync-v2, call
  crates/zalo-app/         AppCore, SQLCipher + FTS5, realtime, sync, call 1:1 & nhóm, media
  crates/zalo-media/       Codec & thiết bị âm thanh/hình ảnh (Opus, H.264, PipeWire/cpal)
scripts/                   Đóng gói Linux (.AppImage/.deb/.rpm) & sinh latest.json có ký Ed25519
docs/                      Tài liệu đóng gói (PACKAGING.md) & trang giới thiệu (site/)
```

Tất cả crate nằm trọn trong workspace này, không phụ thuộc kho mã ngoài.

---

## Tự biên dịch & kiểm thử

```bash
# Chạy chế độ phát triển
cargo run --bin zali

# Kiểm tra biên dịch, clippy và toàn bộ unit test
cargo check
cargo test
cargo test -p zalo-app
cargo clippy --bin zali -- -D clippy::correctness -D clippy::let_underscore_future
```

Trên Windows, chạy `cargo build --release --bin zali` để tạo `target/release/zali.exe`. Zali lưu dữ liệu và thông tin đăng nhập trong hồ sơ riêng, vì vậy lần đầu mở cần quét lại mã QR.

Xem chi tiết thư viện hệ thống và cách đóng gói từng nền tảng tại [docs/PACKAGING.md](docs/PACKAGING.md).

---

## Phát hành

Zali cho Windows kiểm tra bản mới tại [GitHub Releases](https://github.com/ThanhBiHn/zalux-r/releases). Tag phiên bản chạy workflow Windows và tạo manifest cập nhật có mã kiểm tra SHA-256. Các gói Linux và macOS có thể dựng thủ công qua GitHub Actions.

## Giấy phép, Nhãn hiệu & Đóng góp

- **Mã nguồn mở:** Phát hành theo giấy phép **GNU GPL v3.0 (`GPL-3.0-only`)** — xem [LICENSE](LICENSE). Bạn có thể tự do xem mã nguồn, tự biên dịch, kiểm chứng bảo mật và đóng góp; mọi bản phân phối lại có sửa đổi đều phải giữ mở mã nguồn theo cùng giấy phép.
- **Nhãn hiệu:** Tên gọi **"Zalux"** và biểu trưng chính thức được bảo vệ theo [TRADEMARK.md](TRADEMARK.md). Các bản fork công khai có thay đổi hành vi cần đổi tên và icon riêng để tránh gây nhầm lẫn.
- **Đóng góp & Bảo mật:** Xem [CONTRIBUTING.md](CONTRIBUTING.md) và [SECURITY.md](SECURITY.md). Dự án phục vụ nhu cầu nhắn tin cá nhân hằng ngày, không tiếp nhận tính năng spam hay tự động hóa nuôi tài khoản.

## Miễn trừ trách nhiệm & Lưu ý pháp lý

- **Tính chất dự án:** Zali là dự án nghiên cứu kỹ thuật mã nguồn mở độc lập, phi lợi nhuận, **không thuộc, không được tài trợ hay liên kết** dưới bất kỳ hình thức nào với Công ty Cổ phần VNG hoặc Zalo. Tên gọi **"Zalo"** là nhãn hiệu đã đăng ký của Công ty Cổ phần VNG và chỉ được nhắc tới nhằm mô tả khả năng tương thích.
- **Rủi ro tài khoản:** Việc sử dụng ứng dụng khách (client) từ bên thứ ba không nằm trong danh sách phần mềm được Zalo phê duyệt chính thức. Dù ứng dụng phục vụ nhắn tin cá nhân thông thường, không can thiệp hạ tầng máy chủ và không hỗ trợ spam hay tự động hóa, việc đăng nhập vẫn tiềm ẩn nguy cơ bị hệ thống tự động của nền tảng hạn chế hoặc khóa tài khoản. **Người dùng tự chịu hoàn toàn trách nhiệm về mọi rủi ro đối với tài khoản của mình.**
- **Bảo mật dữ liệu:** Ứng dụng hoạt động hoàn toàn cục bộ (*local-first*), mã hóa dữ liệu ngay trên máy người dùng; không thu thập, không lưu trữ và không truyền tải thông tin đăng nhập hay nội dung tin nhắn về bất kỳ máy chủ trung gian nào (ngoài kết nối trực tiếp tới máy chủ Zalo, ứng dụng chỉ truy vấn GitHub Releases công khai khi kiểm tra bản cập nhật).
- **Cung cấp nguyên trạng (AS-IS):** Theo Điều 15 và 16 của giấy phép **GNU GPL v3.0**, phần mềm được cung cấp nguyên trạng không kèm bất kỳ cam kết hay bảo đảm nào; tác giả và cộng đồng đóng góp không chịu trách nhiệm pháp lý đối với mọi thiệt hại trực tiếp hoặc gián tiếp phát sinh từ việc sử dụng phần mềm.
