# Changelog

Các thay đổi đáng chú ý của **Banana Chat**. Theo [Semantic Versioning](https://semver.org/lang/vi/).

---

## [1.2.0] - 2026-11-30

### Added — Tích Hợp Kênh Chat Facebook & Fanpage Đa Nguồn (Cách A: Tách Biệt Tuyệt Đối Khỏi Zalo) + Nhân FMess E2EE & Nghe Gọi Trên `Banana-Chat.exe`
- **Tách biệt hoàn toàn 2 không gian làm việc `Chat Zalo` (`/chat`) và `Chat Facebook` (`/facebook`) theo Cách A (`DefaultLayout.vue`, `MobileLayout.vue`, `FacebookChatView.vue`, `chat-routes.ts`)**:
  - Thanh điều hướng Máy tính tách rõ 2 tab độc lập **`Chat Zalo`** và **`Chat Facebook`**, mỗi kênh có huy hiệu đếm tin chưa đọc riêng biệt (`/api/v1/conversations/channel-unread`); trên Điện thoại bổ sung thanh gạt nhanh **`Zalo | FB`** kèm cử chỉ vuốt sang phải quay lại danh sách hội thoại.
  - Bấm vào thông báo Windows Toast, Web Notification hoặc Web Push màn hình khóa iPhone/Android sẽ tự động nhảy chính xác vào `/chat/:convId` (Zalo) hoặc `/facebook/:convId` (Facebook/Fanpage).
- **Hub Kết nối Kênh 2 nhánh rõ ràng (`ZaloAccountsView.vue`, `FacebookPagesSettings.vue`, `facebook-page-routes.ts`, `facebook-sync-service.ts`, `facebook-scope.ts`)**:
  - Chia rõ **Kết nối Zalo** và **Kết nối Facebook / Fanpage** (gồm **Tab 1: Fanpage Bán Hàng 24/7** qua Meta Graph API và **Tab 2: Facebook Cá Nhân** qua nhân FMess).
  - Bổ sung kiểm tra Token trực tiếp & tự điền Tên/ID/Avatar Page 1-Click (`/api/v1/facebook/pages/inspect-token`), đồng bộ tin nhắn lịch sử ngay sau khi kết nối (`/api/v1/facebook/pages/:id/sync-history`), phân quyền nhân viên Sale phụ trách theo từng Fanpage (`FacebookPageAccess`), đếm ngược cửa sổ phản hồi 24h chuẩn Meta và tự động phát hiện SĐT Việt Nam trong tin nhắn để hợp nhất hồ sơ KH chung với Zalo (`/api/v1/facebook/conversations/:id/link-phone`).
- **Đăng nhập Facebook 1-Chạm & Chọn Fanpage Hàng Loạt chuẩn SapoChat / Pancake (`facebook-oauth-routes.ts`, `FacebookPagesSettings.vue`)**:
  - Hỗ trợ cả **Facebook Login for Business (`config_id`)** lẫn OAuth tiêu chuẩn, tự động nâng cấp lên **Page Access Token vĩnh viễn** mã hóa AES-256-GCM (không lộ token thô ra trình duyệt), tự động kích hoạt `subscribed_apps` và đăng ký Webhook cấp App (`POST /{appId}/subscriptions`).
  - Hoạt động mượt song song trên cả trình duyệt Web (`postMessage`) và ứng dụng máy tính `Banana-Chat.exe` (`pollId` tự bắt phiên đăng nhập ngoài).
- **Đồng bộ trải nghiệm cuộn hội thoại & tải lịch sử sâu chuẩn Zalo (`FacebookChatView.vue`, `facebook-sync-service.ts`)**:
  - Cột trái cuộn vô tận (`100 hội thoại/trang`), cột giữa lăn chuột lên đỉnh tự động tải thêm `50 tin/lần` kèm pill nhân vật Banana Chat, giữ nguyên tọa độ dòng đang đọc (`0px jump`), vạch chia ngày và tự động móc tiếp lịch sử xa hơn từ Meta Graph API (`/api/v1/facebook/conversations/:id/fetch-older`).
- **Tích hợp Nhân FMess (Messenger Cá nhân mã hóa E2EE & Nghe gọi thoại/video WebRTC) + Chống đen màn hình WebView2 trên `Banana-Chat.exe` (`desktop/src-tauri/src/fmess_bridge.rs`, `main.rs`, `facebook-personal-bridge-routes.ts`)**:
  - Mở cửa sổ Messenger Cá nhân tinh gọn qua khay hệ thống Windows, phím tắt **`Alt+M`** hoặc nút bấm trong CRM: đăng nhập trực tiếp phiên chuẩn `facebook.com/messages` (0% checkpoint, giải mã 100% E2EE, hỗ trợ cửa sổ gọi thoại/video WebRTC `gkx 16078`), báo chuông + Popup góc màn hình và đồng bộ 2 chiều lịch sử tin nhắn về `/facebook`.
  - Bổ sung `--disable-features=CalculateNativeWinOcclusion` và bộ lọc BOM UTF-8 giúp cửa sổ `Banana-Chat.exe` luôn hiển thị sắc nét ngay cả khi treo dưới khay hệ thống nhiều ngày qua chế độ ngủ của Windows.

---

## [1.1.8] - 2026-11-27

### Fixed & Added — Avatar Thật & Giải Mã 12 Loại JSON Trên Thông Báo + Tối Ưu Toàn Diện Chat Điện Thoại (Vuốt Quay Lại Kiểu Zalo, Đệm Tai Thỏ iPhone & Nút Tắt Mẫu Tin Nhắn)
- **Hiển thị Avatar thật & Giải mã sạch 12 dạng tin nhắn JSON Zalo trên Thông báo Windows / iPhone (`toast.html`, `main.rs`, `use-desktop-notifications.ts`, `web-push-service.ts`)**:
  - Ô tròn trên Popup thông báo góc màn hình Windows (`Banana-Chat.exe`) nay hiển thị **Avatar thật của khách hàng / nhóm chat** kèm huy hiệu Banana Chat nhỏ ở góc dưới (tự động hiện chữ cái đầu theo màu nếu chưa có ảnh, hoặc `🔒` với nick Riêng tư).
  - Bóc tách sạch toàn bộ 12 dạng payload JSON của Zalo (`image` → `📷 Hình ảnh` / `🖼️ Bộ ảnh`, `file` → `📎 <Tên file>`, `sticker` → `🎴 Nhãn dán`, `video` → `🎥 Video`, `voice` → `🎤 Tin nhắn thoại`, `link` → `🔗 <Tiêu đề>`, `contact_card` → `👤 Danh thiếp`, `call` → `📞 Cuộc gọi`, `location` → `📍 Vị trí`, `bank_transfer` → `💳 Chuyển khoản`, `poll` / `reminder` / `rich`...), chấm dứt hoàn toàn hiện tượng lộ mã JSON `{"title":"","href":...}`.
- **Nâng cấp độ tin cậy Web Push iPhone & Đệm tai thỏ Dynamic Island (`use-web-push.ts`, `sw.js`, `MobileLayout.vue`, `web-push-routes.ts`)**:
  - Tự động gọi `registration.update()` và đối khớp khóa `VAPID` mỗi phiên làm việc để làm mới ngay Service Worker trên các máy iPhone đã lưu App từ bản cũ; mỗi tin nhắn dùng `tag` độc lập giúp màn hình khóa iPhone luôn sáng & báo chuông đầy đủ.
  - Bổ sung khoảng đệm `env(safe-area-inset-top)` trên thanh tiêu đề Mobile để đồng hồ và cột pin iPhone không bao giờ đè lên logo hay nút bấm.
- **Tối ưu giao diện Chat Điện thoại, Nút đóng Mẫu tin nhắn & Vuốt ngang quay lại kiểu Zalo (`MobileChatView.vue`, `MessageThread.vue`, `quick-template-popup.vue`, `use-mobile-swipe-back.ts`)**:
  - Gộp gọn nút `← Quay lại` lên chung hàng tiêu đề hội thoại, đưa icon `😊 Emoji` lên dãy công cụ hàng trên (cuộn ngang 1 dòng gọn gàng) và mở rộng tối đa ô gõ tin nhắn ở hàng dưới.
  - Bổ sung nút **`✕`** + chạm vùng ngoài tự đóng + bấm lại nút `⚡` để bật/tắt bảng **Mẫu tin nhắn** và **Emoji** trên điện thoại.
  - Bổ sung cử chỉ **kéo từ trái sang phải (`Swipe-back`)** kèm hiệu ứng trượt & khóa góc thông minh để quay nhanh về danh sách hội thoại bằng 1 tay giống Zalo / Telegram.

---

## [1.1.7] - 2026-11-27

### Added — Nút 1-Click "Tải App Máy tính (.exe)" trong Menu Cài đặt & Liên kết Tải Công Khai Tự Động Mới Nhất
- **Tích hợp nút `⬇ Tải App Máy tính (.exe)` ngay trên giao diện Web (`DefaultLayout.vue`, `SettingsLayout.vue`, `SystemUpdatePage.vue`, `PersonalAccountPage.vue`)**:
  - Xuất hiện trực tiếp trong menu thả xuống **`⚙ Cài đặt`** trên thanh điều hướng trên cùng (mọi nhân viên Sale và Quản trị viên đều tải được 1-Click), ở chân cột trái trang **Cài đặt**, trong trang **Tài khoản của tôi** và trang **Phiên bản & Cập nhật hệ thống**; tự động ẩn gọn khi người dùng đã đang mở bên trong `Banana-Chat.exe`.
- **Tự động phát hành bản cài đặt mới nhất lên kho GitHub Công khai (`scripts/publish-release-feed.mjs`)**:
  - Tự động đẩy và cập nhật file `Banana-Chat.exe` mới nhất lên đường dẫn cố định `https://github.com/duongbirken2510/birken-releases/releases/download/banana-chat-latest/Banana-Chat.exe` — giúp người dùng ở bất kỳ máy chủ nào bấm tải luôn nhận đúng phiên bản `.exe` mới nhất mà không cần tài khoản GitHub và vẫn bảo mật 100% mã nguồn kho riêng tư.

---

## [1.1.6] - 2026-11-27

### Fixed — Khắc phục lỗi bấm nút "Lưu & Kết nối" trên màn hình Chọn Máy Chủ `Banana-Chat.exe`
- **Sửa lỗi CSP & ACL Tauri v2 chặn sự kiện bấm nút trên `Banana-Chat.exe` (`desktop/ui/index.html`, `desktop/ui/toast.html`, `desktop/src-tauri/build.rs`, `capabilities/default.json`, `tauri.conf.json`, `main.rs`)**:
  - Chuyển toàn bộ các nút `Lưu & Kết nối`, chọn nhanh `🌐 chat.deta.vn` / `⚡ Local (:7776)` và thẻ thông báo Popup sang `addEventListener` chuẩn DOM kèm bật `dangerousDisableAssetCspModification` (khắc phục triệt để việc Tauri v2 tự chèn hash `sha256-...` làm vô hiệu hóa `onclick` inline trên WebView2).
  - Bổ sung đầy đủ quyền ACL (`allow-connect-to-server`, `allow-set-server-url`, `allow-open-server-picker`) và lệnh điều hướng trực tiếp từ nhân Rust (`connect_to_server`) giúp bấm `Lưu & Kết nối` vào thẳng `https://chat.deta.vn` ngay lập tức (không phụ thuộc phiên bản hiện tại của máy chủ).

---

## [1.1.5] - 2026-11-27

### Added — Thông báo Đẩy Màn hình khóa iPhone (iOS 16.4+) / Android / Web Push (`VAPID`) 100% Miễn phí
- **Tự động cấp khóa VAPID & Điều phối Web Push bảo mật theo phân quyền (`web-push-service.ts`, `web-push-routes.ts`, `emit-chat.ts`)**:
  - Tự sinh cặp khóa ECDSA P-256 (`VAPID`) ngay lần khởi động đầu tiên và mã hóa khóa bí mật `AES-256-GCM` lưu bền trong PostgreSQL (`web_push_vapid_keys`) — không cần chỉnh sửa file `.env` khi cập nhật Docker trên VPS.
  - Bộ lọc chống SSRF tuyệt đối: chỉ chấp nhận endpoint `HTTPS` cổng `443` của Apple (`*.push.apple.com`), Google FCM, Mozilla Autopush và Windows WNS; tự động dọn sạch các thiết bị đã gỡ app (`404` / `410`).
  - Tôn trọng 100% phân quyền nick Zalo (`resolveAuthorizedZaloRecipients`) và chế độ **Riêng tư** (`privacyMode === 'main'` tự động ẩn tên khách & nội dung trên màn hình khóa nếu chưa mở phiên OTP).
- **Service Worker hiển thị thông báo & chạm mở thẳng hội thoại (`frontend/public/sw.js`, `MobileChatView.vue`, `use-desktop-notifications.ts`)**:
  - Xử lý sự kiện `push` và `notificationclick`: hiển thị thông báo đẩy kèm logo Banana Chat trên màn hình khóa iPhone / Android ngay cả khi đã tắt màn hình hoặc vuốt đóng ứng dụng; bấm vào thông báo nhảy thẳng vào đúng cuộc trò chuyện `/chat/:convId`.
- **Giao diện 1 chạm cho iPhone / Android & Nút bắn thử sau 3 giây (`MobileLayout.vue`, `PersonalAccountPage.vue`, `use-web-push.ts`)**:
  - Tự nhận diện Safari iPhone/iPad: hướng dẫn 2 bước bấm **Chia sẻ ⬆️ → Thêm vào MH chính** khi đang mở bằng tab Safari thường, và hiện thanh bật nhanh 1 chạm ngay khi mở từ biểu tượng ngoài Màn hình chính.
  - Bổ sung nút **`📲 Bắn thử sau 3 giây (Khóa máy để xem)`** để người dùng bấm thử, tắt màn hình iPhone và kiểm tra trực tiếp thông báo sáng lên trên màn hình khóa.

---

## [1.1.4] - 2026-11-27

### Fixed & Added — Nâng cấp `Banana-Chat.exe` Chọn/Đổi Máy Chủ Đa Tên Miền + Icon Chuối Khay Đồng Hồ & Sửa Thanh Cửa Sổ PWA
- **`Banana-Chat.exe` hỗ trợ Chọn & Chuyển đổi Máy chủ đa tên miền (`desktop/src-tauri/src/main.rs`, `desktop/ui/index.html`, `LoginView.vue`)**:
  - **Lần đầu mở dừng lại cho chọn Server**: Không tự động nhảy vội vào `localhost:7776` khi chưa thiết lập; người dùng dễ dàng chọn `https://chat.deta.vn`, `http://localhost:7776` hoặc nhập bất kỳ tên miền Server riêng nào của doanh nghiệp (lưu bền trong `%APPDATA%\vn.banana.chat.crm\desktop-prefs.json`, từ lần thứ 2 tự động vào thẳng).
  - **Đổi máy chủ 1-Click mọi lúc**: Bổ sung mục **`🌐 Đổi máy chủ kết nối...`** ngay trong menu chuột phải của Icon cạnh đồng hồ Windows và nút **`🌐 Đổi máy chủ kết nối`** dưới chân màn hình Đăng nhập Desktop.
  - **Đồng bộ Icon Trái Chuối thật trên Khay đồng hồ & Góc cửa sổ**: Nhúng trực tiếp ảnh RGBA `32x32` từ logo **Banana Bubble** vào `Banana-Chat.exe` kèm chấm đỏ báo tin chưa đọc sắc nét.
- **Xử lý dứt điểm cụm nút cửa sổ xanh lá `⋯ — □ ✕` đè lên menu ở chế độ Web App PWA (`manifest.json`, `index.html`, `DefaultLayout.vue`)**:
  - Gỡ bỏ `window-controls-overlay` trong `manifest.json` để thanh tiêu đề cửa sổ nằm tách biệt phía trên, đồng thời đổi `theme_color` sang màu tối `#0e0e16` đồng bộ thanh điều hướng và thêm CSS bảo vệ khoảng đệm phải cho các máy đã cài PWA từ bản cũ (không bao giờ che nút Chuông, Loa và Avatar).

---

## [1.1.3] - 2026-11-27

### Fixed & Added — Khóa cứng Thu phóng Khung Giao diện Điện thoại (Chuẩn Native App) & Zoom Ảnh Thông minh trong Lightbox
- **Khóa cứng tỷ lệ giao diện Mobile `1:1` — Chặn thu phóng lệch khung (`index.html`, `main.css`, `use-mobile-zoom-lock.ts`)**:
  - Cập nhật thẻ `viewport` (`minimum-scale=1.0, maximum-scale=1.0, user-scalable=no, interactive-widget=resizes-content`), gắn `touch-action: manipulation` toàn cục và chặn cử chỉ pinch 2 ngón (`gesturestart` / multi-touch) trên iOS Safari 10+ để giao diện điện thoại mượt chắc như Zalo/Telegram App, không bao giờ bị trôi mất nút Gửi.
  - Tự động đặt `font-size: 16px` trên màn hình cảm ứng (`<= 1024px`) cho ô soạn tin nhắn (`.tiptap-input`), ô tìm kiếm (`.cl-search`) và các thẻ `input / textarea / select` nhằm triệt tiêu hoàn toàn lỗi iPhone tự phóng to và kẹt màn hình khi mở bàn phím ảo (giao diện máy tính giữ nguyên không đổi).
- **Ngoại lệ thu phóng thông minh trong Hộp xem ảnh Lightbox (`MessageThread.vue`)**: Hỗ trợ chụm 2 ngón, chạm đúp (`1x` ↔ `2.4x`), lăn chuột và kéo trượt xem chi tiết ảnh/hóa đơn khách gửi ngay trong Lightbox mà không làm lệch tỷ lệ ứng dụng bên ngoài; tự động trả về `100%` khi chuyển hoặc đóng ảnh.
- **Đồng bộ thanh tiêu đề Mobile (`MobileLayout.vue`)**: Thay biểu tượng robot `CRM` cũ bằng bộ nhận diện **Banana Chat** kèm nút bật/tắt nhanh âm báo tin nhắn và nút làm mới trang.

---

## [1.1.2] - 2026-11-25

### Fixed & Added — Hiệu ứng Nhân vật Banana Chat khi Tải tin cũ & Khóa cứng Vị trí Đọc (Chống Nhảy về Đáy)
- **Pill nổi Nhân vật Banana Chat khi cuộn lên tải lịch sử (`MessageThread.vue`, `use-chat.ts`)**: Hiển thị biểu tượng linh vật **Banana Chat** nhún nhảy mượt mà kèm vòng sáng vàng-ngọc và dòng chữ *"Đang tải tin nhắn cũ hơn..."* ngay mép trên khung chat (0px xê dịch bố cục, thời lượng hiển thị tối thiểu `380ms` mượt mắt không chớp giật).
- **Khóa cứng vị trí tin nhắn đang đọc — Chặn dứt điểm lỗi nhảy về tin mới nhất (`MessageThread.vue`, `scroll-anchor-rules.ts`, `ChatView.vue`)**:
  - Neo chính xác tọa độ phần tử DOM (`data-msg-id`) đầu tiên đang nằm trong tầm mắt người dùng trước và sau khi chèn gói tin nhắn cũ, kết hợp khóa tạm `overflow-anchor` để khung nhìn đứng yên tuyệt đối tại dòng đang đọc.
  - Tách riêng `refreshConversationDetail()` cho sự kiện nền `zalo-labels-synced` để không gọi lại `fetchMessages()` làm mất các trang tin cũ vừa tải; hủy ngay các hẹn giờ `scrollToBottom()` khi người dùng chủ động lăn chuột lên; và hiển thị nút nổi **`↓ Có N tin nhắn mới`** khi có tin realtime mới đến lúc đang đọc tin cũ trên cao (đồng bộ cả giao diện Mobile `MobileChatView.vue`).

---

## [1.1.1] - 2026-11-25

### Fixed & Added — Thay sạch Icon chữ `Z` cũ trong `.ico`/PWA & Thêm nút Làm mới (`↻`) trong Cửa sổ App
- **Loại bỏ triệt để logo chữ `Z` cũ (`banana-bubble.ico`, `favicon.ico`, `icon.ico`, `pwa-*.svg`)**: Tái tạo toàn bộ file `.ico` đa độ phân giải (`16x16` → `256x256`) từ hình gốc **Banana Bubble**, xóa toàn bộ file `zalocrm*` / `stepwell*` tồn dư, và cấp mã định danh PWA mới (`id: "/?app=banana-chat"`, `?v=111`) để nút `Open in app` của Chrome/Edge hiển thị đúng biểu tượng quả chuối.
- **Nút Làm mới trang (`↻`) trong cửa sổ App (`DefaultLayout.vue`)**: Khi người dùng đã mở trong chế độ ứng dụng độc lập (`Mở như app` hoặc `Banana-Chat.exe`, nơi không có thanh địa chỉ trình duyệt), vị trí nút *Mở như app* tự động chuyển thành nút **`↻` (Làm mới)** tiện lợi bằng chuột.
- **Biên dịch lại `Banana-Chat.exe` (`v1.1.1`)**: Nhúng biểu tượng `.ico` Banana Chat mới trực tiếp vào file thực thi Windows.

---

## [1.1.0] - 2026-11-25

### Added & Fixed — Nút `Mở như app` (Chuẩn Banana-OS) & Kiểm tra Phiên bản 3 Tầng Không Cần `GITHUB_TOKEN`
- **Nút `🖥️ Mở như app` + Bật/Tắt nhanh âm thanh trên Thanh điều hướng (`DefaultLayout.vue`, `use-pwa-app.ts`, `manifest.json`, `sw.js`)**:
  - Đồng bộ trải nghiệm của **Banana-OS**: người dùng mở trên Chrome/Edge bấm **1 click `Mở như app`** để cài đặt ứng dụng PWA độc lập (tạo icon riêng cho từng tên miền máy chủ khách hàng, không cần biên dịch `.exe` riêng) hoặc mở ngay cửa sổ App gọn không thanh địa chỉ trên mạng LAN HTTP; nút tự động ẩn khi đã ở bên trong cửa sổ App.
  - Bổ sung nút biểu tượng loa `🔊/🔇` ngay cạnh chuông thông báo trên thanh điều hướng để bật/tắt nhanh tiếng chuông tin nhắn mới chỉ với 1 click.
- **Kiểm tra phiên bản mới 3 tầng tự động — Không cần cấu hình `GITHUB_TOKEN` (`update-service.ts`, `publish-release-feed.mjs`)**:
  - **Tầng 1**: GitHub Releases / Contents API (nếu có `GITHUB_TOKEN`).
  - **Tầng 2**: Đọc kênh metadata phiên bản công khai (`duongbirken2510/birken-releases/main/banana-chat/version.json` & `CHANGELOG.md`) — giúp **mọi container Docker và máy chủ khách hàng kiểm tra phiên bản mới tức thì không cần `GITHUB_TOKEN`**, trong khi kho mã nguồn gốc `Banana-Chat` vẫn giữ kín **100% Private**.
  - **Tầng 3**: Tự động đối chiếu `git ls-remote --tags --refs origin` ngay trên máy chủ có kho `.git` (Windows / Linux Git checkout).
  - Hiển thị rõ dòng cấu hình `PLATFORM_ADMIN_EMAILS=<email_đang_đăng_nhập>` trên trang Cập nhật để chủ máy chủ dễ dàng cấp quyền 1-Click.

---

## [1.0.9] - 2026-11-24

### Added & Security — Thông báo & Âm thanh Desktop/Web Phân quyền theo Nick + Nhảy thẳng Hội thoại
- **Phân quyền chặt thông báo tin nhắn đến 2 lớp (`emit-chat.ts` + `use-desktop-notifications.ts`)**:
  - **Lớp 1 (Backend Socket.IO)**: Sự kiện `chat:message` của kênh Zalo nay chỉ phát tới các room `user:${userId}` của nhân sự thực sự có quyền trên nick đó (`owner`/`admin`, chủ nick `ownerUserId`, nhân viên được cấp `ZaloAccountAccess`, và Trưởng/Phó phòng quản lý nhánh phòng ban đó) — chặn dứt điểm rò rỉ nội dung & thông báo nhầm sang máy nhân viên không phụ trách.
  - **Lớp 2 (Frontend + Desktop Bridge v4)**: Gỡ bỏ cơ chế nghe lén `WebSocket` thô trong Rust Desktop App; thay bằng bộ điều phối toàn cục `useDesktopNotifications()` kiểm tra đối chiếu `/api/v1/zalo-accounts` kèm tùy chọn chỉ báo theo *Phạm vi nick đang lọc* trên khung Chat.
- **Cài đặt Bật/Tắt Âm thanh & Popup lưu bền đồng bộ 2 chiều (`PersonalAccountPage.vue` + `main.rs`)**:
  - Bổ sung thẻ **Thông báo & Âm thanh tin nhắn** ngay trong `Cài đặt → Tài khoản của tôi` (gạt bật/tắt Chuông báo, bật/tắt Popup góc màn hình, chọn Phạm vi nick nhận thông báo, nút *Nghe thử & Xem thử*).
  - Trên ứng dụng Desktop (`Banana-Chat.exe`), bổ sung thêm mục bật/tắt Popup dưới khay đồng hồ Windows (System Tray), lưu bền vào `%APPDATA%/vn.banana.chat.crm/desktop-prefs.json` qua các lần tắt mở máy và đồng bộ tức thời 2 chiều với giao diện Web.
- **Bấm thông báo nhảy chính xác 100% tới đúng hội thoại (`/chat/:convId`)**: Nối trực tiếp `activate_from_toast` (từ cả Popup góc màn hình Desktop lẫn Web Notification) vào Vue Router `/chat/:convId` kèm tự động nhận diện chuyển sang đúng nick (`shouldAdoptNickScope`) dù nhân viên đang đứng ở bất kỳ trang nào (`/dashboard`, `/contacts`, `/settings`...).
- **Biên dịch lại `Banana-Chat.exe` (`v1.0.9`)**: Hỗ trợ thêm kết nối trực tiếp tới các máy chủ Self-Hosted mạng nội bộ (`192.168.x.x:7776`, `10.x.x.x`) ngay trong cửa sổ Desktop App.

---

## [1.0.8] - 2026-11-24

### Added & Fixed — Hỗ trợ toàn diện Kho mã nguồn GitHub Private (`GITHUB_TOKEN`)
- **Kiểm tra phiên bản & Changelog cho kho Private (`update-service.ts`)**: Khi khai báo `GITHUB_TOKEN` (quyền `Contents: Read-only`) trong `.env`, hệ thống đọc trực tiếp `VERSION` và `CHANGELOG.md` thông qua GitHub Contents API (`Accept: application/vnd.github.raw+json`) thay vì `raw.githubusercontent.com`; rút ngắn cache lỗi tạm thời xuống 30 giây để nhận ngay sau khi cập nhật `.env`.
- **Sửa hiển thị trạng thái & cảnh báo thiếu `GITHUB_TOKEN` (`SystemUpdatePage.vue`)**: Khi kho GitHub ở chế độ Private mà máy chủ chưa cấu hình `GITHUB_TOKEN` (hoặc token hết hạn/thiếu quyền, GitHub trả `404`/`401`), hiển thị rõ huy hiệu `Cần GITHUB_TOKEN` kèm hướng dẫn cụ thể — dứt điểm lỗi treo chữ *"Đang kiểm tra..."* và không còn báo nhầm *"đang là phiên bản mới nhất"*.
- **Cập nhật Git an toàn không lộ khóa trên CLI (`banana-update.sh`, `updater.mjs`, `update-state.ts`, `.env.example`)**: Tự động truyền xác thực `GITHUB_TOKEN` cho `git fetch` / `git pull` thông qua biến môi trường `GIT_CONFIG_*` (không ghi token vào `.git/config`, không lộ trên `ps aux`), đồng thời redact mọi mẫu `github_pat_*` / `ghp_*` / `Basic` trong nhật ký cập nhật.

---

## [1.0.7] - 2026-11-24

### Security, UX & Polish — Hoàn thiện chu trình v1.0.6 & Tinh chỉnh Trải nghiệm
- **Gắn thông tin người thực hiện (`Dương Birken · duongbirken.deta.vn`)**: Hiển thị tinh gọn tại chân trang Đăng nhập / Thiết lập ban đầu (`LoginView.vue`, `SetupView.vue`) và góc dưới thanh bên Cài đặt / trang Cập nhật hệ thống (`SettingsLayout.vue`, `SystemUpdatePage.vue`) mà không làm rối giao diện trực chat `/chat`.
- **Sửa dứt điểm lỗi bật kép 2 thông báo đỏ khi gọi AI Suggest (`ai-routes.ts`, `ChatContactPanel.vue`, `api/index.ts`)**: Chạy im lặng khi tự động gợi ý ngầm lúc mở Tab CRM (tránh spam thông báo đỏ khi chưa nhập API Key AI); phân loại rõ lỗi cấu hình / khóa AI / lỗi nhà cung cấp ngoài thành mã `400`/`422`/`429` kèm thông điệp tiếng Việt dễ hiểu thay vì `500`, đồng thời bổ sung cờ `_silentErrorToast` / `_globalToastShown` trong Axios interceptor để không bao giờ hiện chồng 2 toast lỗi cùng lúc.
- **Gia cố `NEW-02-CONFIG` & `NEW-02-STALE` (`update-service.ts`, `update-state.ts`, `.env.example`)**: Đặt mặc định `ALLOW_WEB_SELF_UPDATE=false` trong `.env.example`; chuyển `canActorSelfUpdate()` sang **fail-closed** (bắt buộc khai báo tường minh `PLATFORM_ADMIN_EMAILS` khi bật Self-Update); kiểm tra `acquireUpdateLock()` trước `isUpdateInProgress()` và ghi ngay `child.pid` vào `update.lock` sau `spawn()` để tự động mở khóa tức thì khi tiến trình updater cũ bị ngắt thay vì phải chờ hết TTL 15 phút.
- **Gia cố `SEC-12` chống DNS Rebinding & IPv6 Transition (`ssrf-guard.ts`)**: Ghim trực tiếp địa chỉ IP đã vượt kiểm tra DNS vào kết nối `node:https` (`lookup` pinned IP + TLS SNI `servername` + chặn 100% redirect `3xx`) xuyên suốt AI providers, Webhook và Zapier; chặn bổ sung các dải IPv6 nhúng IPv4 (`::ffff:` dạng hex, `64:ff9b::/96` NAT64, `2002::/16` 6to4, `2001:0::/32` Teredo, `::/96`, `100::/64`, `2001:db8::/32`).
- **Hoàn thiện Vận hành & P2 Cleanups**: Thêm persistent volume `banana_system_state:/var/lib/banana-chat/.banana-system` vào `docker-compose.yml` để giữ `previousVersion` bền vững qua recreate container; bật `dotfiles: 'deny', list: false` cho frontend static (`app.ts`); mã hóa URL `spreadsheetId` (`google-sheets.ts`); khóa `https:` + `redirect: 'error'` tại `zinstant-proxy-routes.ts`; dừng an toàn khi thiếu Git tag đích trong `scripts/updater.mjs` và kiểm tra regex `BANANA_IMAGE_TAG` trong `scripts/banana-update.sh`.

---

## [1.0.6] - 2026-11-24

### Security & Stability — Mở khóa chuẩn Staging & Self-Hosted (`REG-01`, `NEW-01`–`NEW-04`, `FB-REDACT`, `SEC-12`)
- **Vá `REG-01` (Tệp khách hàng `P2011`)**: Khôi phục `@default([])` cho `CustomerList.tagRuleNames` và `FriendRequestBatchJob.autoTagNames` kèm migration #120 (`120/120 migrations`, giữ nguyên **0 Prisma schema drift**), truyền tường minh `tagRuleNames: []` tại toàn bộ 4 điểm khởi tạo tệp.
- **Vá `NEW-01` (Cô lập `/files/` & bảo vệ `pg_dump`)**: Dời thư mục trạng thái cập nhật ra ngoài `uploadDir` (`.banana-system`), bật `dotfiles: 'deny'` + `index: false` + `list: false` cho `@fastify/static`, truyền thông số kết nối `pg_dump` hoàn toàn qua biến môi trường (`PGHOST`/`PGPASSWORD`), đặt quyền `0600` cho file `.dump` và tự động redact mọi mật khẩu/token trong `update.log`.
- **Vá `NEW-02` & `NEW-04` (Khóa Self-Update đa tenant & Atomic Lockfile)**: Khóa mặc định `ALLOW_WEB_SELF_UPDATE=false` trong code (bật qua `.env` kèm `PLATFORM_ADMIN_EMAILS` cho máy chủ Self-Hosted), chống race condition TOCTOU bằng atomic lockfile (`wx`) tự động thu hồi stale lock, hỗ trợ checkout đúng tag `vX.Y.Z` trong `updater.mjs` và giới hạn rate-limit cho `changelog?force=1`.
- **Vá `FB-REDACT` (`redact.ts`)**: Sửa dứt điểm lỗi `TypeError` khi đọc hội thoại Facebook (`zaloAccount === null`) trên cả danh sách chat, tin nhắn, Dashboard và AI Suggest; bỏ mock che lỗi trong bộ test.
- **Vá `NEW-03` & `RENDER-ORG` & `SEC-12`**: Gỡ bỏ hoàn toàn secret/UUID cứng cũ tại `system-notify-routes.ts` + bắt buộc `authMiddleware` & `requireGrant('user', 'create')` + ẩn raw error 500; nối `orgId` xuyên qua wrapper `renderTemplate`/`renderTemplateDetailed` (`automation.ts`); bổ sung kiểm tra IP nội bộ sau phân giải DNS (`assertSafeOutboundUrlResolved` trong `ssrf-guard.ts`); kích hoạt chính thức `.github/workflows/`.

---

## [1.0.5] - 2026-11-24

### Changed — Chuẩn hóa Tài liệu & Phát hành GitHub Releases
- **Viết lại toàn bộ `CONTRIBUTING.md` và `SECURITY.md`** dành riêng cho **Banana Chat** (`duongbirken2510/Banana-Chat`), gỡ bỏ toàn bộ liên kết/thông tin dự án cũ.
- **Bổ sung mục Lịch sử phiên bản** vào `README.md` và phát hành đầy đủ **GitHub Releases** kèm Release Notes tiếng Việt chi tiết cho toàn bộ chuỗi phiên bản `v1.0.0` → `v1.0.5`.
- **Cập nhật bài test `v104-system-update.test.ts`** đọc động từ file `VERSION` để tự động tương thích mọi đợt nâng cấp phiên bản sau này.

---

## [1.0.4] - 2026-11-24

### Added — Hệ thống Kiểm tra phiên bản, Thông báo cập nhật & Tự cập nhật (Self-Update + Auto-Rollback)
- **Single Source of Truth (`VERSION` + `CHANGELOG.md`)**: Đồng bộ phiên bản giữa server, frontend, desktop và Docker image; mọi API phản hồi kèm header `X-App-Version`.
- **Kiểm tra phiên bản & Changelog tự động (`GET /api/v1/system/version`, `GET /api/v1/system/changelog`)**: Backend đối chiếu GitHub Releases (cache 6 giờ, có nút kiểm tra ngay), hiển thị chi tiết tính năng mới trước khi bấm cập nhật, kèm danh sách tác vụ đang chạy (`broadcasts`, `groupScans`, `friendBatches`).
- **Trạng thái bền qua restart (`update_state.json`)**: Theo dõi `lastGoodVersion` và `previousVersion` lúc boot trên mọi môi trường (Docker & Native) để luôn biết phiên bản lùi an toàn.
- **1-Click Self-Update + Auto-Rollback (`POST /api/v1/system/update`, `GET /api/v1/system/update/status`, `scripts/updater.mjs`)**: Cho môi trường Git checkout (Windows/Linux/systemd) — tự động backup PostgreSQL (`pg_dump`), stash file tracked bẩn, pull bản mới, build backend/frontend, chạy `prisma migrate deploy`, khởi động lại sạch, poll `/health` + `/version` tối đa 90s và tự động `git reset --hard <oldSha>` nếu bản mới lỗi.
- **Script cập nhật Docker chuẩn cổng 7776 (`scripts/banana-update.sh`)**: Tự động backup DB, kéo/build image mới, migrate, kiểm tra sức khỏe và hỗ trợ rollback nhanh theo tag phiên bản.
- **Giao diện `Cài đặt → Cập nhật hệ thống` + Badge thông báo**: Chấm báo bản mới trên menu Cài đặt cho `owner`/`admin`, thanh tiến trình từng bước realtime, hộp copy lệnh cho Docker, và thanh nhắc nhẹ cho Sale tải lại trang khi server vừa nâng cấp xong.

---

## [1.0.3] - 2026-11-24

### Security & Operations Hardening
- **Vá 5 lỗ hổng P0 (`SEC-01`–`SEC-05`)**: Khóa phân cấp vai trò + thu hồi refresh token + ẩn `tempPassword` khi resend credentials; chuyển `rotateRefreshToken` sang CAS-first; tắt `/api/v1/admin/rbac/create-test-users` trên production; chặn `admin` handoff/bulk-assign lên `owner`; kiểm tra `orgId` trước khi hủy/xóa chiến dịch broadcast trong RAM.
- **Vá P1/P2 (`SEC-06`, `SEC-08`–`SEC-13`)**: Chặn SSRF redirect (`redirect: 'error'`) & ẩn upstream error body trên Webhook/Zapier/AI; sanitize `:href` XSS trên `special-message-renderer.vue`; áp dụng `getZaloScope` + khóa privacy trên `friend-request-batch`; cấu hình `TRUST_PROXY` (mặc định `'loopback'`); hỗ trợ AI trên hội thoại Facebook cho Sale; ẩn raw error ở 41 điểm `status(500)` trên production.
- **Gia cố vận hành (`OPS-01`–`OPS-04`)**: Thêm `workerConnection.on('error')`, bật `--requirepass` cho Redis, khóa bind mặc định `127.0.0.1`, Dockerfile non-root `USER node` + `npm ci` + `exec node`, gỡ `'unsafe-eval'` khỏi Tauri CSP, và đối soát sạch **0 drift** (`119/119 migrations`, `prisma migrate diff --exit-code` = `0`).

---

## [1.0.2] - 2026-11-24

### Fixed
- Sửa lỗi cột `thread_type` trong migration `20260728120000_fix_conversation_thread_type_column` (dứt điểm lỗi `P2022`).
- Sửa lỗi `nameClean` trên Facebook Page connect, thêm `target: ES2022` cho backend, hoàn thiện `requireZaloAccess` & gửi file đính kèm Facebook (`sendFbAttachment`), thêm `prisma/seed.ts`, và tách riêng `test:unit` / `test:integration`.

---

## [1.0.1] - 2026-11-24

### Fixed
- Hoàn thiện migration bổ sung cho Facebook Messenger & AI Agents, vá toàn bộ 14 phát hiện P0 từ báo cáo kiểm thử đầu tiên (cross-tenant Socket.IO room isolation, IDOR AI Agent/Zinstant/Telegram Bridge, Sequence Engine rollover 22h–24h & media-only blocks, XSS, và `GET /health` trả `503` khi mất DB).

---

## [1.0.0] - 2026-11-23

### Added
- Ra mắt **Banana Chat** độc lập trên cổng chuẩn `7776` (Multi-channel Conversational CRM: Zalo + Facebook Messenger + AI Agents + Desktop Cockpit Tauri).

---
