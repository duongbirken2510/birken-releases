# Changelog

Các thay đổi đáng chú ý của **Banana Chat**. Theo [Semantic Versioning](https://semver.org/lang/vi/).

---

## [1.3.21] - 2026-12-17

### Fixed & Improved — Hiển thị Caption Media WhatsApp/Facebook, chống lặp Router RBAC & triệt tiêu lỗi V8 Heap OOM đa tài khoản
- **Sửa lỗi ẩn nội dung chữ (Caption) trên tin nhắn Ảnh / Video / File của WhatsApp & Facebook**:
  - Bổ sung lưu đầy đủ trường `caption` đồng bộ cùng `description` và `title` khi nhận hoặc kéo lịch sử media từ WhatsApp (`whatsapp-listener-factory.ts`), đồng thời kích hoạt AI Trực & Dịch tự động ngay cả khi khách gửi câu hỏi đính kèm hình ảnh/tài liệu (`ai-auto-reply-service.ts`).
  - Nâng cấp bộ đọc `getCleanMessageText` trên `WhatsAppChatView.vue` và `FacebookChatView.vue` tương thích ngược cả `caption`, `description`, `text` để toàn bộ tin nhắn media cũ trong Database lập tức hiển thị lại phần chữ và nút **🌐 Dịch**.
  - Cập nhật `formatMessagePreview` (`use-desktop-notifications.ts`) hiển thị đúng nội dung chữ đính kèm ảnh/video/file ở cột danh sách hội thoại và loại bỏ tên file tự sinh `whatsapp-xxxx.jpg` khi khách gửi ảnh không kèm chữ.
- **Sửa dứt điểm lỗi kẹt màn hình trắng (`Infinite Redirect Loop`) & rớt phiên đăng nhập khi máy chủ khởi động lại**:
  - Thay chuyển hướng cứng `/chat` bằng `resolveFallbackAuthorizedRoute` trong `router/index.ts` và đồng bộ phân quyền hiển thị menu trên `DefaultLayout.vue` để tài khoản nhân viên mới chưa gán nhóm quyền luôn vào thẳng trang hợp lệ (`/settings/personal/profile`), tuyệt đối không xảy ra vòng lặp vô tận.
  - Phân tách rõ lỗi xác thực (`401` / khóa tài khoản) với lỗi mạng hoặc cổng `502/503/504` tạm thời trong `stores/auth.ts` và `api/index.ts`: giữ an toàn `token` + `refreshToken`, khôi phục hồ sơ từ `cachedUser` khớp JWT và tự động kết nối lại nền khi backend restart.
- **Khắc phục triệt để lỗi sập ngầm `JavaScript heap out of memory` khi chạy nhiều tài khoản Zalo & WhatsApp**:
  - Nâng trần bộ nhớ V8 Old Space của tiến trình `node dist/app.js` trong `docker/Dockerfile` và `docker-compose.yml` lên `3584 MB` (`NODE_MAX_OLD_SPACE_SIZE`, tách độc lập sau khi `prisma migrate deploy` kết thúc).
  - Gắn TTL `10 phút`, giới hạn tối đa `200` mục và lược bỏ buffer nhị phân nặng (`jpegThumbnail`, `scansSidecar`) khỏi `sentPlaintextProtoCache` của WhatsApp; tuần tự hóa đồng bộ đa nick Zalo (`concurrency = 1` kèm nhịp nghỉ GC `1.5s–2.5s` giữa từng nick) trong `friend-sync-cron.ts` và `zalo-pool.ts`.

---

## [1.3.20] - 2026-12-08

### Fixed & Improved — Đồng bộ quyền xem/sửa Hồ sơ KH cho nhân viên trực nick & tối ưu Cột Phải 3 Tab (`Hồ sơ` · `CRM` · `Ảnh/Link`)
- **Sửa lỗi nhân viên trực nick không xem/lưu được Giới tính & Hồ sơ khách hàng (`contact-scope.ts`)**:
  - Đồng bộ quyền truy cập và chỉnh sửa Hồ sơ khách hàng (`assertContactVisible`, `assertContactEditable`, `getContactScope`, `ensureContactCollaborator`) theo đúng phân quyền kênh (**Zalo** mức `chat`/`admin`, **WhatsApp** và **Facebook**): nhân viên được cấp quyền phụ trách nick có thể xem đầy đủ và cập nhật Giới tính, Tên, SĐT, Ngày sinh, Trạng thái phễu, Ghi chú của khách trên nick đó (vẫn chặn chỉnh sửa đối với tài khoản chỉ có quyền `read` — Chỉ xem).
- **Tối ưu Cột thông tin bên phải chuẩn 3 Tab trực quan (`Hồ sơ` | `CRM` | `Ảnh/Link`)**:
  - **Tab `Hồ sơ`**: Chỉ hiển thị gọn **Thông tin khách hàng + Khung Ghi chú** ngay bên dưới để nhân viên mở hội thoại là đọc và gõ được ghi chú ngay trong tầm mắt, không phải cuộn.
  - **Tab `CRM`**: Tách riêng không gian rộng rãi cho cụm **`AI Chăm sóc` + `Liên kết Kho & CRM` + `Tra tồn kho & Báo giá`** và danh sách *Sale / Nick cùng chăm*.
  - **Tab `Ảnh/Link`**: Nhãn tab ngắn gọn vừa khít 1 hàng ngang, bên trong giữ đầy đủ 3 mục *Ảnh/Video · File · Link* theo ngày.

---

## [1.3.19] - 2026-12-08

### Added & Improved — Tinh gọn Cột Phải chuẩn Zalo PC 2 Tab (`Hồ sơ` & `Ảnh / File / Link`) cho cả 3 kênh
- **Tinh gọn tối đa Cột thông tin bên phải (`ChatContactPanel.vue`)**:
  - Loại bỏ toàn bộ các khối rườm rà, trùng lặp và ít sử dụng: 3 ô điểm màu trên đỉnh (`Lead / Priority / Engagement`), tab `Điểm`, thẻ `Engagement 4 tuần`, `Nhiệt KH`, bộ lọc `Timeline / Hoạt động`, tab `Lịch hẹn`, khối `AI gợi ý / Tóm tắt` ở cột phải và thanh 3 tab tiếng Anh dưới đáy (`PROFILE | MEDIA | FOLLOW-UP`).
  - Gom gọn Tab **`Hồ sơ`** trong một tầm mắt: Header tinh gọn (Avatar + Tên + UID + Trạng thái phễu), Thông tin liên hệ (`Tên KH`, `SĐT`, `Tên gợi nhớ` đồng bộ Zalo), thẻ **`📦 Liên kết Kho & CRM`**, cảnh báo **`🤝 Cùng chăm`** (chỉ hiện khi có từ 2 nick/nhân viên cùng chăm) và khung **`📝 Ghi chú`** thuần túy.
- **Ra mắt Tab `Ảnh / File / Link` chuẩn Zalo PC (`ConversationSharedMediaPanel.vue` + `/shared-media`)**:
  - Phân nhóm theo ngày (`Hôm nay`, `Hôm qua`, `DD/MM/YYYY`) với 3 mục chuyển nhanh: **`Ảnh/Video`** (lưới 3 cột phóng to Lightbox & phát Video trực tiếp), **`File`** (thẻ chứng từ/PDF/Excel/Word kèm dung lượng, tìm kiếm tên file & tải xuống 1 chạm) và **`Link`** (liệt kê toàn bộ liên kết đã gửi kèm sao chép nhanh).
  - Hỗ trợ đồng bộ trên cả 3 nền tảng (**Zalo, WhatsApp, Facebook**) và mở rộng cột phải cho cả **Hội thoại Nhóm** (tiện tra cứu hóa đơn, chứng từ, tài liệu trong nhóm).

---

## [1.3.18] - 2026-12-08

### Added & Improved — Ghim hội thoại cố định thứ tự lên đầu cho cả 3 kênh (Zalo, WhatsApp, Facebook) & đồng bộ 2 chiều Zalo gốc
- **Neo cứng nhóm Hội thoại Đã ghim lên đầu danh sách (cố định thứ tự `pinnedAt`)**:
  - Nâng cấp API danh sách hội thoại (`GET /api/v1/conversations`) luôn tách riêng khối hội thoại đã ghim đặt lên trên cùng (giữ nguyên thứ tự ghim cố định ngay cả khi có tin nhắn mới hoặc hội thoại ghim đã lâu chưa nhắn tin), đồng thời xử lý khớp phân trang không trùng lặp khi cuộn tải thêm.
  - Khi hội thoại **đang ghim** có tin nhắn mới: cập nhật nội dung xem trước & số tin chưa đọc tại chỗ, **không bị đảo vị trí** giữa các hội thoại ghim.
  - Khi hội thoại **không ghim** có tin nhắn mới: tự động nhảy lên **đầu nhóm không ghim** (ngay bên dưới các hội thoại ghim, không bao giờ đè lên trên hội thoại ghim).
- **Mở rộng Ghim hội thoại lên đầu (`📌`) đồng bộ cả 3 nền tảng (Zalo, WhatsApp, Facebook)**:
  - Hỗ trợ bấm chuột phải (**Ghim hội thoại lên đầu / Bỏ ghim hội thoại**) và nút `📌` ngay trên thanh tiêu đề khung chat / menu `⋮` (tiện thao tác trên cả máy tính lẫn điện thoại) cho **Zalo, WhatsApp và Facebook**, đồng bộ tức thì qua WebSocket (`chat:pinned` / `chat:unpinned`).
- **Đồng bộ 2 chiều danh sách Ghim từ Zalo gốc (`getPinConversations`)**:
  - Tự động kéo danh sách nhóm và cá nhân đã ghim sẵn trên Zalo điện thoại / Zalo PC của từng nick về CRM khi kết nối, định kỳ làm mới và khi mở màn hình Chat (giữ trạng thái ghim độc lập theo từng nick Zalo).

---

## [1.3.17] - 2026-12-08

### Added & Improved — Bổ sung Báo cáo Automation & AI Trực, tối giản menu về thẳng Chat & sửa hiển thị chuông tắt thông báo
- **Sửa lỗi khuất biểu tượng tắt thông báo (`🔕`) khi tên nhóm/hội thoại dài**:
  - Bọc phần tên hội thoại vào thẻ rút gọn `ellipsis` riêng và cố định vị trí icon `🔕` trên cả 3 kênh (**Zalo, WhatsApp, Facebook**); giữ cơ chế bật/tắt thông báo độc lập theo từng nick.
- **Tối giản thanh điều hướng vào thẳng Chat & hoàn thiện màn `Tổng quan điều hành`**:
  - Bỏ nút `Dashboard` rời ngoài thanh menu ngang (mặc định `/` và bấm Logo vào thẳng màn hình `/chat`).
  - Nâng cấp `Báo cáo ▾ → Tổng quan điều hành` với số liệu thật 100% (kết nối đa kênh Zalo/WhatsApp/Facebook, số hội thoại chưa rep, biểu đồ tin nhắn 14 ngày, số tin gửi thực của Top Sale) và mở khóa nút **Xuất Excel** tổng hợp 3 sheet.
- **Phát triển mới màn hình `Báo cáo ▾ → Automation & AI Trực` (`/reports/automation`)**:
  - Thống kê trực quan theo kỳ (`Hôm nay / 7 ngày / 30 ngày`) cho 4 nhóm tự động hóa: Tổng tin tự động & % đóng góp, hoạt động **AI Trực** theo từng tài khoản, tiến độ & tỷ lệ thành công các **Chiến dịch Broadcast**, chuỗi chăm sóc (`Sequences`) và Top **Mẫu tin nhắn nhanh (`/`)** dùng nhiều nhất.

---

## [1.3.16] - 2026-12-07

### Added — Hiển thị dải avatar thành viên đã xem tin nhắn trong Nhóm Zalo (chuẩn Zalo gốc)
- **Dải avatar người đã xem dưới tin nhắn tự gửi cuối cùng (`GroupSeenStrip.vue`)**:
  - Ghi nhận cộng dồn danh sách thành viên nhóm đã đọc tin (`seenUids`) theo thời gian thực qua WebSocket Zalo và cập nhật trực tiếp lên khung chat không cần tải lại trang.
  - Hiển thị tối giản ở dưới tin tự gửi cuối cùng (hỗ trợ cả tin nhắn đơn lẫn Album ảnh): tối đa 6 avatar tròn nhỏ (`20×20px`, tự động hiển thị chữ cái đầu màu sắc nếu chưa có ảnh) kèm huy hiệu `+N` khi đông người xem.
  - Bấm vào dải avatar mở popup gọn **`Đã xem (N)`** liệt kê Tên Zalo + Ảnh đại diện + Thời gian xem (bấm tiếp vào từng thành viên để xem thẻ hồ sơ Zalo / kết bạn).
- **Tối ưu tra cứu hồ sơ nhóm gộp 1 lượt (`/api/v1/zalo-user-info/batch`)**:
  - Gộp toàn bộ danh sách UID thành viên chưa có trong cache vào 1 lời gọi `getUserInfo(uids[])` duy nhất kèm bộ đệm 10 phút và đối chiếu dự phòng từ CSDL nội bộ, giảm hơn 90% số lượt gọi lên Zalo.

---

## [1.3.15] - 2026-12-06

### Improved — Khay lưu tạm ảnh & tệp đính kèm trước khi gửi (kiểu Zalo PC) đồng bộ cả 3 kênh
- **Khay đính kèm tạm thời (`StagedMediaTray.vue` + `use-staged-media.ts`)**:
  - Áp dụng cho cả 3 thao tác đầu vào: Dán ảnh/tệp từ Clipboard (`Ctrl+V` / `Cmd+V`), Kéo-thả trực tiếp vào khung chat, và nút Chọn ảnh / Chọn tệp.
  - Hiển thị số lượng đính kèm (`3 ảnh`, `2 ảnh · 1 tệp`), nút `Xoá tất cả`, dải thumbnail `64×64px` (bấm vào xem phóng to kiểm tra trước khi gửi), thẻ tài liệu PDF/Word/Excel/ZIP, nút `✕` bỏ lẻ từng mục và ô `[ + ]` thêm tệp mới.
  - Nháp đính kèm được lưu riêng cho từng cuộc trò chuyện (chuyển sang khách khác không mất ảnh đang chờ) và tự động giải phóng bộ nhớ sau khi gửi/xóa.
- **Đồng bộ xuyên suốt Zalo, WhatsApp & Facebook trên Web, Ứng dụng Máy tính và Điện thoại**:
  - Nhấn `Enter` hoặc nút Gửi `➤` sẽ gửi đồng thời toàn bộ ảnh/tệp đang lưu tạm (gom thành album trên Zalo) cùng nội dung văn bản đang gõ.
  - Sửa lỗi mất nội dung văn bản khi vừa gõ chữ vừa gửi tệp đính kèm trên kênh Facebook Messenger.

---

## [1.3.14] - 2026-12-04

### Improved — Thay hàng chip tag bị khuất bằng nút lọc `🏷 Nhãn ▾` xổ danh sách dọc có tìm kiếm
- **Component lọc nhãn dùng chung (`TagFilterDropdown.vue`) trên Zalo, WhatsApp và Facebook**:
  - Đặt gọn ngay cạnh ô Tìm kiếm (bỏ hẳn hàng chip ngang bị cắt chữ, tiết kiệm thêm 1 tầng chiều cao ở đầu cột hội thoại).
  - Bấm vào xổ danh sách dọc đầy đủ mọi nhãn (hiển thị đúng tên đẹp + emoji + chấm màu từ bảng nhãn v2 & Zalo thay vì mã slug thô), tích hợp ô tìm kiếm không dấu tức thì và điều hướng phím mũi tên.
  - Khi đang chọn lọc 1 nhãn, nút chuyển sang dạng thẻ màu nổi bật kèm nút `✕` để bỏ lọc trong 1 chạm.

---

## [1.3.13] - 2026-12-04

### Fixed & Improved — Sửa cập nhật Desktop 1-Click, Popup tự tắt & Tối giản ô soạn tin + Header WhatsApp Mobile
- **Ứng dụng Máy tính (`Banana-Chat.exe` / `.dmg` v1.3.6)**: Cấp quyền gọi lệnh `get_desktop_app_info` & `install_desktop_update` trong Tauri manifest, bổ sung tên miền `*.stepwell.vn` vào danh sách tin cậy, đồng thời khắc phục triệt để lỗi Popup thông báo không tự đóng sau 5 giây trên Windows (đồng bộ `show()`/`hide()` trên UI thread & thanh đếm ngược mượt mà).
- **Tách riêng phiên bản Máy chủ (`v1.3.13`) & Ứng dụng Máy tính (`v1.3.6`)**: Trang Cập nhật hệ thống hiển thị đúng số phiên bản từng thành phần; tài khoản nhân viên chỉ thấy phiên bản máy chủ & thẻ ứng dụng máy tính (ẩn ô quản trị & dòng cấu hình `.env`).
- **Ô gõ tin nhắn 1 hàng & placeholder đầy đủ trên Zalo / WhatsApp / Facebook**: Thanh công cụ trên cùng cố định 1 hàng, ẩn icon phụ trên điện thoại; placeholder ngắn gọn `Gõ tin nhắn… (gõ "/" chèn mẫu)` không bị cắt dòng.
- **Tối giản thanh trên cùng hội thoại WhatsApp & Facebook trên điện thoại**: Chuyển 4 nút (`Tự dịch`, `Đồng bộ`, `Gọi`, `Tắt TB`) thành nút icon vuông gọn gàng, ẩn nhãn dài tránh đè chữ trên màn hình nhỏ.

---

## [1.3.12] - 2026-12-04

### Improved - Giao diện điện thoại gọn hơn, tập trung xem và trả lời tin nhắn
- Bỏ nút quản lý kết nối kênh (mở trang Cài đặt dành cho máy tính) khỏi thanh trên cùng của ứng dụng điện thoại.
- Nút **Tin nhắn mới** trên điện thoại nằm ngay sau ô tìm kiếm cùng một hàng thay vì chiếm riêng một dòng.

---

## [1.3.11] - 2026-12-04

### Fixed - Điện thoại đăng nhập tài khoản nhân viên vẫn nhận thông báo đẩy của tài khoản admin trước đó
- Thiết bị nhận thông báo đẩy nay được **gỡ khỏi tài khoản cũ ngay khi đăng xuất** và **đăng ký lại cho tài khoản mới ngay khi đăng nhập** (trước đây cờ đồng bộ chỉ chạy 1 lần mỗi phiên nên đổi tài khoản trong cùng phiên giữ nguyên thiết bị của admin).
- Máy chủ vốn đã lọc đúng theo quyền nick (chủ nick, admin, người được cấp quyền, trưởng phòng); lỗi nằm ở việc gắn thiết bị với sai người dùng.

---

## [1.3.10] - 2026-12-03

### Fixed - Nhân viên được cấp quyền nick không còn bị báo 'Bạn không có quyền thao tác trên nick này' khi gắn nhãn Zalo; chiến dịch đã hủy gửi tiếp được
- Gắn/đồng bộ nhãn Zalo (`labels/assign-thread`, `labels/touch`) nay cho phép mọi nhân viên có quyền xem/chat nick (ZaloAccountAccess), không chỉ chủ nick hoặc admin.
- Chiến dịch đã hủy còn khách đang chờ có nút **Tiếp tục gửi phần còn lại**; hủy/tạm dừng luôn đồng bộ lại bộ đếm từ danh sách khách.

---

## [1.3.9] - 2026-12-03

### Fixed — Giữ nguyên lựa chọn `groupIds = []` khi khôi phục chiến dịch cũ
- Sửa điều kiện backfill danh sách người nhận (`broadcast-service.ts`) giữ nguyên mảng rỗng `[]` khi chiến dịch cũ lưu `targetMode = 'both'` nhưng không chọn nhóm Zalo nào, tránh tự động gom thêm danh sách nhóm ngoài ý muốn.

---

## [1.3.8] - 2026-12-03

### Added & Fixed — Chiến Dịch Bền Vững Tự Chạy Tiếp Sau Restart & Bảng Danh Sách Khách Hàng Realtime
- **Lưu trạng thái từng khách hàng xuống PostgreSQL (`broadcast_recipients`, migration `20261203152000_broadcast_recipients_realtime`)**:
  - Chụp cố định toàn bộ danh sách mục tiêu (thứ tự `#1..#N`, SĐT, nick gửi) ngay lúc khởi chạy và cập nhật trạng thái (`pending` → `sending` → `sent` | `failed`) ngay sau từng khách, loại bỏ hoàn toàn nguy cơ gửi trùng hoặc mất tiến độ do chỉ lưu mỗi 20 tin trước đây.
- **Tự động chạy tiếp khi máy chủ khởi động lại & gỡ kẹt zombie (`broadcast-service.ts`, `broadcast-routes.ts`, `app.ts`)**:
  - Khi máy chủ restart giữa chừng lúc chiến dịch đang `running`, hệ thống tự chờ tài khoản Zalo kết nối lại rồi nối tiếp đúng các khách còn `pending` (kèm đối chiếu lịch sử tin nhắn đã gửi để không gửi trùng cả các chiến dịch cũ tạo trước bản `v1.3.8`).
  - Xử lý graceful shutdown (`SIGTERM`/`SIGINT`) giữ nguyên trạng thái `running` sạch sẽ và bổ sung fallback DB cho nút `Tạm dừng` / `Dừng lại` để không bao giờ kẹt trạng thái zombie.
- **Giao diện danh sách khách hàng realtime trong Chi tiết chiến dịch (`BroadcastDetailView.vue`)**:
  - Hiển thị **thanh trạng thái nhịp gửi trực tiếp** kèm đếm ngược từng giây (đang gửi tới ai, đang giãn nhịp an toàn hay đang nghỉ 75s chống chặn tin nhắn Zalo sau mỗi 12 khách).
  - Bảng danh sách khách hàng cập nhật trực tiếp qua Socket.IO delta (`broadcast:recipient-update`, tự duy trì token qua `createAppSocket`), có 5 chip lọc trạng thái (`Tất cả / Đang gửi / Thành công / Đang chờ / Gửi lỗi`), tìm kiếm nhanh, phân trang 50 dòng/trang, công tắc **Theo dõi đang gửi**, nút **Gửi lại** từng khách lỗi và **Gửi lại tất cả lỗi**.

---

## [1.3.7] - 2026-12-03

### Improved — Tinh gọn đầu cột hội thoại & 4 chip lọc 1 dòng đồng bộ cả 3 kênh (Zalo, WhatsApp, Facebook)
- **Bỏ hàng nhãn `PHẠM VI XEM` dư thừa** trên cả 3 kênh, nén thanh chọn phạm vi xuống **1 dòng `36px`** gọn gàng (`Tất cả · ● N online ▾`, tự ẩn `0 offline` và chỉ hiện chấm đỏ `● N lỗi` khi có tài khoản mất kết nối).
- **Chuyển nút `🔒 Riêng tư` trên Zalo vào bên trong cửa sổ Quản lý thư mục / phạm vi (`FolderManagePopup.vue`)**; thanh chọn phạm vi chỉ hiển thị ký hiệu mở khóa nhỏ `🔓` khi đang bật chế độ riêng tư.
- **Đưa nút thao tác nhanh (`36×36px`) lên hàng 1 cùng thanh chọn phạm vi** (`💬+` trên Zalo, `🔄` & `💬+` trên WhatsApp, `📞` & `🔄` trên Facebook), giải phóng **hàng 2 Tìm kiếm rộng `100%`**.
- **Nén 4 thẻ lọc nhanh thành 1 hàng chip ngang `28px`** (`Chưa đọc`, `Chưa rep`, `Đình trệ`, `Sẵn sàng` / `Còn 24h`) đồng nhất trên cả Zalo, WhatsApp và Facebook, mở rộng không gian hiển thị danh sách hội thoại.

---

## [1.3.6] - 2026-12-03

### Fixed - Sửa lỗi dịch báo "Máy chủ lỗi" do cổng dịch miễn phí Google bị chặn 429
- Bộ dịch dự phòng không cần API key nay chạy nhiều tầng: Google GTX (2 client, tự nghỉ 2 phút khi bị 429) → MyMemory (tự chia đoạn dài), thay vì chỉ 1 cổng.
- Khi mọi cổng miễn phí quá tải, trả thông báo rõ ràng hướng dẫn nhập API key tại Cài đặt → API & Webhook → Cấu hình AI (mã 422 thay vì 500).

---

## [1.3.5] - 2026-12-03

### Added & Fixed — Dịch Trực Tiếp 2 Chiều Trên Hội Thoại, Thống Nhất Thanh Tiện Ích & Click Link 3 Kênh, Xem Trực Tiếp File Video MP4 Trên Zalo & Khắc Phục Lỗi Tự Mở Chrome Khi Xem Định Vị Trên MacBook
- **Dịch trực tiếp 2 chiều ngay trong khung chat cho WhatsApp & Facebook (`ai-translate-service.ts`, `ai-routes.ts`, `whatsapp-listener-factory.ts`, `UnifiedChannelComposer.vue`, `20261203091500_conversation_live_translation`)**:
  - **Chiều nhận tin (Ngoại ngữ → Tiếng Việt)**: Công tắc **`🌐 Tự dịch`** ngay trên đầu cuộc trò chuyện tự động dịch mọi tin nhắn ngoại ngữ của khách sang Tiếng Việt ngay dưới bong bóng chat và lưu cố định vào Database (`Message.metadata.translations`, chỉ dịch 1 lần duy nhất, mở lại hiện tức thì `0ms`), kèm nút **`🌐 Dịch`** 1 chạm trên từng tin nhắn lẻ.
  - **Chiều soạn tin (Tiếng Việt → Ngôn ngữ khách, phím tắt `Alt + T`)**: Cụm nút **`🌐 Dịch`** + chọn ngôn ngữ đích (`Auto theo khách / EN / ZH / LO / KM / TH / ES / FR / JA / KO / RU / DE / AR`) dịch câu tiếng Việt đang gõ sang văn phong thương mại quốc tế kèm dòng nghĩa kiểm chứng và nút **`↺ Hoàn tác Tiếng Việt`**.
- **Thống nhất thanh công cụ soạn thảo, Click Link & Lightbox ảnh/video chuẩn Zalo cho WhatsApp & Facebook (`UnifiedChannelComposer.vue`, `ChannelMediaLightbox.vue`, `channel-msg-format.ts`, `media-routes.ts`, `Avatar.vue`)**:
  - Đồng bộ Avatar tài khoản đang gửi góc trái ô nhập (kèm huy hiệu `Z` / `W` / `F`), Emoji, Gửi ảnh + **`Ctrl+V` dán ảnh chụp màn hình từ Clipboard**, Gửi tệp, **Chèn trực tiếp từ Kho Media CRM** sang WhatsApp/Facebook, Định dạng chữ WhatsApp (`*Đậm*`, `_Nghiêng_`, `~Gạch~`), Tạo nhắc hẹn khách hàng và Mẫu tin nhắn nhanh (`/`).
  - Bật nhận diện click mở link URL (`https://...`), lăn chuột phóng to ảnh trong Lightbox và phát Video Popup trực tiếp trên cả WhatsApp & Facebook.
- **Nâng cấp xem trực tiếp Video & tệp `.mp4 / .mov / .webm` trên Zalo (`message-bubble.vue`)**:
  - Bổ sung nút **`▶ Xem`** mở thẳng Popup phát video cho các file `.mp4 / .mov / .webm` gửi dưới dạng đính kèm tệp và loại trừ hoàn toàn việc nhận nhầm link video Zalo CDN là ảnh tĩnh.
- **Khắc phục triệt để lỗi tự động nhảy ra cửa sổ Chrome khi mở hội thoại có tin nhắn Định vị trên MacBook (`special-message-renderer.vue`, `desktop/src-tauri/src/main.rs`)**:
  - Chuyển sang hiển thị bản đồ lưới Tile `<img>` định tâm chính xác theo tọa độ kèm ghim đỏ trên ứng dụng Desktop (không dùng `<iframe>` gây kích hoạt sự kiện redirect `maps/embed` của `WKWebView` macOS), đồng thời bổ sung danh sách trắng subframe embed trong nhân Rust Tauri (`v1.3.5`).

---

## [1.3.4] - 2026-12-03

### Fixed — Khắc Phục Triệt Để Lỗi `"Duplicated"` Khi Gửi Chiến Dịch Nhiều Ảnh / Video Zalo & Sửa Hiển Thị Lịch Sử Tin Nhắn Trong Khung Chat WhatsApp
- **Sửa lỗi khung giữa không hiển thị danh sách tin nhắn khi mở hội thoại WhatsApp (`WhatsAppChatView.vue`)**:
  - Đồng bộ `openConversation()` và `loadOlderMessages()` gọi đúng `GET /api/v1/conversations/:id/messages` (song song với `GET /api/v1/conversations/:id` và tự động đánh dấu đã đọc `mark-read`), hiển thị đầy đủ toàn bộ lịch sử tin nhắn đã nhận & đã gửi trong khung chat `/whatsapp`.
- **Cổng điều phối mili-giây tăng dần `acquireDistinctZaloUploadTick` theo từng nick Zalo (`zalo-reliable-send.ts`, `chat-routes.ts`)**:
  - Xử lý dứt điểm xung đột `let clientId = Date.now()` bên trong thư viện lõi `zca-js` (`uploadAttachment.js`) khi tải đợt 3 ảnh song song (`Promise.all`), đảm bảo mỗi lệnh `uploadAttachment` luôn nhận một mốc `Date.now()` riêng biệt tuyệt đối (cách nhau tối thiểu `18ms`) trong khi các luồng truyền tải HTTP lên CDN Zalo vẫn chạy song song tốc độ cao.
  - Bổ sung cơ chế tự động nhận diện mã `"Duplicated"` ngoại lai (ví dụ khi nhân viên bấm gửi ảnh tay trên cùng nick đúng mili-giây chiến dịch đang chạy) để tự nghỉ lệch nhịp và tải lại ngay thay vì đánh trượt khách hàng.
- **Đồng bộ gửi Video gốc không trùng `clientId` (`video-processor.ts`)**:
  - Gộp `[videoPath, thumbPath]` vào chung một lần gọi `api.uploadAttachment` để `zca-js` tự tăng `clientId++` cho video và ảnh thu nhỏ, loại bỏ hoàn toàn nguy cơ lỗi `"Duplicated"` khi gửi video.

---

## [1.3.3] - 2026-12-03

### Added & Fixed — Gắn AI Trực Đa Kênh Cho WhatsApp, Bổ Sung WhatsApp Vào `API & Webhook` (`send-by-phone`), Khóa Cứng Hồ Sơ Facebook Theo UID & Cập Nhật App Máy Tính 1-Click
- **Tích hợp đầy đủ các số WhatsApp vào `🤖 Bảng Điều Khiển AI Trực — Chăm Sóc Đa Kênh` (`warehouse-crm-widget.js`, `zalochat-bridge`, `chat-routes.ts`)**:
  - Đọc và đồng bộ tự động toàn bộ số WhatsApp đã kết nối lên hộp thoại **`🤖 AI Trực`** trên thanh menu trên cùng (theo đúng thứ tự **`Zalo` · `WhatsApp` · `Facebook`**), kèm thanh lọc nhanh 4 tab kênh, hỗ trợ chọn **Brain (Bộ não)**, **Nhân sự AI**, **Tự động gửi / Chỉ tạo nháp**, gửi ảnh sản phẩm SKU qua `/upload-image`, chống giẫm chân khi nhân viên đang chat và tự động lên đơn sang Kho CRM.
- **Nâng cấp `API & Webhook` & cổng gửi tin theo SĐT `POST /api/public/messages/send-by-phone` hỗ trợ WhatsApp (`ApiSettingsView.vue`, `api-integration-routes.ts`, `public-api-routes.ts`, `20261202234500_api_integration_whatsapp_support`)**:
  - Cho phép chọn **Số WhatsApp mặc định (`[WhatsApp] ...`)** hoặc **Nick Zalo (`[Zalo] ...`)** cho từng Website / Kho trong `API & Webhook`.
  - Khi gọi `send-by-phone` bằng API Key gắn với số WhatsApp (hoặc truyền `"channel": "whatsapp"`), hệ thống tự chuẩn hóa SĐT VN/quốc tế sang `@s.whatsapp.net`, tự tạo Hồ sơ Khách hàng + Hội thoại trên `/whatsapp` nếu khách mới đặt hàng lần đầu, gửi tin qua bộ điều tiết an toàn `WhatsAppSendBudget` và ghi log đầy đủ.
- **Khóa cứng thư mục Cookie riêng theo từng mã UID Facebook Cá nhân & Nút Cập Nhật Tự Động App Máy Tính 1-Click (`fmess_bridge.rs`, `main.rs`, `SystemUpdatePage.vue`, `FacebookPagesSettings.vue`)**:
  - Lưu cố định bảng ánh xạ `UID Facebook ↔ Thư mục hồ sơ riêng (uid-<UID>)` vào `fb-profiles-map.json` trên ổ cứng máy tính, khắc phục triệt để việc mở lại nick **Thắm Nguyễn** bị hiện phiên của **Duong Phan** (tự động cấp thư mục sạch riêng khi phát hiện hồ sơ cũ bị đổi chủ).
  - Bổ sung khung kiểm tra **Phiên bản Ứng dụng Máy Tính (`Banana-Chat.exe` / `.dmg`)** tách biệt rõ với phiên bản Docker trên Server cùng nút **`⚡ Cập nhật App Máy Tính 1-Click`** ngay trong trang `Phiên bản & Cập nhật`.

---

## [1.3.2] - 2026-12-02

### Improved — Tinh Gọn Thanh Menu PC, Đồng Bộ Giao Diện Mobile 3 Kênh, Nút Xoay Vòng Đồng Bộ & AI Agent Cho WhatsApp, Và Đa Hồ Sơ Facebook Cá Nhân
- **Tinh gọn thanh điều hướng trên PC (`DefaultLayout.vue`)**:
  - Đưa mục **`Marketing`** lên ngay sau **`Facebook`** (thứ tự chuẩn trên PC: `Dashboard` · `Zalo` · `WhatsApp` · `Facebook` · `Marketing` · `Khách hàng ▾` · `Báo cáo ▾` · `Cài đặt ▾`), đồng thời gộp 4 nút **`Bạn bè`**, **`Khách hàng`**, **`Lịch hẹn`**, **`Kho ảnh`** thành một menu thả xuống **`Khách hàng ▾`** gọn thoáng.
- **Nút xoay vòng đồng bộ tin nhắn cũ & gắn AI quản lý trên WhatsApp (`whatsapp-routes.ts`, `ai-agent-service.ts`, `ai-auto-reply-service.ts`, `AiAgentsPage.vue`, `public-api-routes.ts`)**:
  - Bổ sung nút xoay vòng **`🔄 Đồng bộ`** (`POST /api/v1/whatsapp/accounts/:id/sync-history`) trên cả danh sách hội thoại `/whatsapp` và từng thẻ số đã kết nối tại `/settings/channels/whatsapp`, kéo ngay toàn bộ nhóm `@g.us`, 50 tin nhắn cũ hơn của các cuộc trò chuyện đang mở và ảnh đại diện khách hàng.
  - Nâng cấp **`Cài đặt → AI Agents`** (`/settings/crm/ai-agents`) và bộ tự động trả lời (`triggerAutoReply`) hỗ trợ gắn Agent AI riêng cho từng số **WhatsApp** (bên cạnh Zalo) với đầy đủ chế độ `Auto / Draft / Hybrid`, khung giờ làm việc, thư viện kiến thức PDF/DOCX, tự nhường quyền 30 phút khi nhân viên chat và kiểm soát hạn mức an toàn `WhatsAppSendBudget`; đồng thời bổ sung `GET /api/public/accounts` cho cầu nối **Javis AI / Banana-OS** (`🤖 AI Trực`).
- **Sửa lỗi mở WhatsApp trên điện thoại & đồng bộ giao diện Mobile Zalo – WhatsApp – Facebook (`router/index.ts`, `WhatsAppChatView.vue`, `FacebookChatView.vue`)**:
  - Gỡ chốt chặn điều hướng cũ khiến thao tác chạm vào **`WhatsApp`** trên điện thoại bị đẩy ngược về `/chat`, đồng thời đồng bộ thanh trượt ngang chọn tài khoản (`[👥 Tất cả] [Nick 1] [Nick 2] [🔄]`) của **WhatsApp** và **Facebook** giống hệt **Zalo Mobile** (ẩn khung `PHẠM VI XEM` & 4 ô thống kê cồng kềnh của máy tính).
- **Hỗ trợ đăng nhập song song nhiều tài khoản Facebook Cá nhân độc lập trên Desktop App (`fmess_bridge.rs`, `main.rs`, `FacebookPagesSettings.vue`)**:
  - Bổ sung cơ chế tách hồ sơ WebView độc lập (`slot-1`, `slot-2`, `slot-3`... với thư mục lưu trữ Cookie & khóa E2EE riêng biệt) trong **`Banana-Chat.exe` / `.dmg`**, cho phép thêm và chạy đồng thời nhiều nick Facebook cá nhân ngay trên cùng 1 máy tính (hoặc từ nhiều máy nhân viên) mà không bị đăng xuất chồng chéo.

---

## [1.3.1] - 2026-12-02

### Improved — Sửa Hiển Thị Avatar Khách Facebook, Thanh 3 Kênh 2 Hàng Trên Mobile & Đồng Bộ Lịch Sử Tin Nhắn Cũ WhatsApp
- **Sửa triệt để lỗi gộp nhầm SĐT hotline nội bộ & vỡ ảnh avatar trên kênh Facebook (`facebook-sync-service.ts`, `FacebookChatView.vue`, `facebook-personal-bridge-routes.ts`)**:
  - Tự động tách riêng các hội thoại khách Facebook cá nhân bị gắn nhầm vào SĐT hotline nội bộ công ty, khôi phục đúng tên thật và ảnh đại diện thật của từng khách hàng; đồng thời chặn vĩnh viễn việc tự động gộp khách vào SĐT của nick Zalo/WhatsApp nội bộ.
  - Tự động sao lưu (mirror) ảnh đại diện khách hàng từ Facebook CDN (`fbcdn.net`) và WhatsApp vào kho tệp nội bộ (`/files/...`) để không bao giờ hết hạn chữ ký ảnh, kết hợp dọn sạch URL `graph.facebook.com/.../picture` lỗi 400 cũ và gắn `@error` tự động rơi về vòng tròn chữ cái.
- **Tối ưu giao diện Mobile 2 hàng rõ ràng (`MobileLayout.vue`, `MobileChatView.vue`, `WhatsAppChatView.vue`, `FacebookChatView.vue`)**:
  - Tách riêng **Hàng 1** (Logo + nút tiện ích thoáng rộng) và **Hàng 2** (Thanh chuyển nhanh 3 kênh **`Zalo` – `WhatsApp` – `Facebook`** cỡ lớn dễ bấm kèm huy hiệu tin chưa đọc), đồng thời tự thu gọn Hàng 2 khi mở khung chat chi tiết để nhường tối đa không gian cho bàn phím ảo.
- **Đồng bộ tin nhắn cũ & ảnh đại diện khách hàng WhatsApp (`whatsapp-listener-factory.ts`, `whatsapp-routes.ts`, `WhatsAppChatView.vue`)**:
  - Tự động nhập danh sách hội thoại & tin nhắn gần đây từ điện thoại qua gói `messaging-history.set` ngay khi liên kết số mới (không gây nổ chuông làm phiền), kèm nút **`🔄 Đồng bộ tin cũ`** gọi `fetchMessageHistory` kéo thêm 50 tin nhắn lịch sử sâu hơn theo yêu cầu.

---

## [1.3.0] - 2026-12-02

### Added — Kết Nối Đa Tài Khoản WhatsApp Cá Nhân (`@whiskeysockets/baileys@7.0.0`) & Chuẩn Hóa 3 Kênh `Zalo – WhatsApp – Facebook`
- **Tách riêng kênh `WhatsApp` độc lập theo thứ tự `Zalo – WhatsApp – Facebook` (`DefaultLayout.vue`, `WhatsAppChatView.vue`, `WhatsAppAccountsSettings.vue`, `use-channel-unread.ts`)**:
  - Tinh gọn nhãn thanh điều hướng trên cùng thành **`Zalo`**, **`WhatsApp`** (huy hiệu xanh `#25D366` đếm tin chưa đọc độc lập) và **`Facebook`**, tối ưu không gian cho cả màn hình Laptop 1366px.
  - Bổ sung trang **`Cài đặt → Kết nối WhatsApp`** (`/settings/channels/whatsapp`) hỗ trợ liên kết không giới hạn số WhatsApp cá nhân & quốc tế (`+84`, `+1`, `+61`, `+86`...) bằng **2 phương thức**: **Quét mã QR trực tiếp** hoặc **Nhập mã ghép nối 8 ký tự trên điện thoại** (tiện lợi khi điện thoại ở xa), kèm cấu hình Proxy HTTP/SOCKS5 riêng cho từng số, chế độ Riêng tư và phân quyền nhân viên phụ trách.
  - Xây dựng bàn làm việc **`/whatsapp`** 3 cột đồng bộ với Zalo & Facebook: bộ lọc **Phạm vi xem** đa số WhatsApp, mở hội thoại mới theo SĐT quốc tế/VN, 4 thẻ lọc nhanh (`Chưa đọc / Đã đọc / Chưa rep / Nhóm`), chat nhóm `@g.us`, trích dẫn trả lời (`Quote`), gửi nhận Ảnh / Video / Tin nhắn thoại / PDF, tích xanh `✓✓` đã nhận/đã xem thời gian thực, tắt thông báo từng hội thoại (`🔕`) và kết nối trực tiếp cột phải `Hồ sơ KH` + `AI Chăm sóc` + `Kho CRM` + cầu Public API/Webhook cho **Banana-OS & Javis AI**.
- **7 chốt an toàn vận hành & chống khóa SIM WhatsApp (`modules/whatsapp/*`, `20261202210000_whatsapp_multi_account_phase21`)**:
  - Chạy chế độ nền `markOnlineOnConnect: false` giúp **điện thoại chính vẫn đổ chuông thông báo bình thường 100%**, lưu khóa mã hóa đầu cuối Signal bằng `AES-256-GCM` trực tiếp trong PostgreSQL có phân tách RLS đa tổ chức, tự động quy đổi định danh `@lid ↔ @s.whatsapp.net` để hợp nhất khách hàng theo SĐT, và tích hợp bộ điều tiết `WhatsAppSendBudget` (giãn cách tối thiểu `3 giây + jitter`, trần `300 tin/ngày/số`, tối đa `5 số lạ/ngày`, khóa cứng gửi chiến dịch hàng loạt cho số lạ).

### Fixed — Khắc Phục Triệt Để Lỗi Thông Báo Tin Nhắn Mới Làm Mất Chuột & Ngắt Gõ Phím Trên App Máy Tính (`Banana-Chat.exe` / `.dmg`)
- **Bảo vệ 2 lớp chống cướp tiêu điểm bàn phím/chuột (`use-desktop-notifications.ts`, `desktop/src-tauri/src/main.rs`, `tauri.conf.json`)**:
  - **Lớp Web (có hiệu lực ngay lập tức không cần cài lại App)**: Khi nhân viên đang gõ phím trực tiếp trong cửa sổ `Banana-Chat.exe` (`document.hasFocus() === true`), hệ thống tự động chỉ phát chuông báo nhẹ và cập nhật huy hiệu tin mới mà không bật cửa sổ Toast ngoài góc màn hình gây giật mất con trỏ chuột.
  - **Lớp Native Windows/macOS (`v1.3.0`)**: Cấu hình cửa sổ `"toast"` sang `"focusable": false` kết hợp cờ Win32 `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST` + `ShowWindow(SW_SHOWNOACTIVATE)` để thông báo góc màn hình không bao giờ chiếm quyền điều khiển bàn phím của ứng dụng đang mở.

---

## [1.2.5] - 2026-12-02

### Added — Tắt Thông Báo Từng Hội Thoại Đa Kênh Đồng Bộ 2 Chiều Zalo (`🔕`) & Lọc Nhóm Theo Tag Zalo Điện Thoại Khi Gửi Hàng Loạt
- **Tắt/Bật thông báo theo từng hội thoại cá nhân & nhóm trên cả Zalo lẫn Facebook (`mute-service.ts`, `chat-routes.ts`, `emit-chat.ts`, `web-push-service.ts`, `ConversationList.vue`, `conversation-context-menu.vue`, `MessageThread.vue`, `FacebookChatView.vue`, `use-desktop-notifications.ts`)**:
  - Hỗ trợ đầy đủ 4 mốc thời gian chuẩn Zalo (**`Trong 1 giờ`**, **`Trong 4 giờ`**, **`Cho đến 8:00 sáng`**, **`Cho đến khi mở lại`**) kèm nút **`🔔 Bật lại thông báo`** tại cả **Menu chuột phải** cột danh sách hội thoại lẫn **Menu `⋮` góc trên bên phải** khung chat.
  - **Đồng bộ 2 chiều với Zalo điện thoại (`zca-js` `setMute` / `getMute`)**: Khi nhân viên tắt/bật thông báo trên Banana Chat, lệnh được đẩy trực tiếp sang Zalo thật; ngược lại khi tài khoản Zalo kết nối hoặc đồng bộ định kỳ, hệ thống tự động kéo danh sách nhóm/hội thoại đã tắt tiếng sẵn trên điện thoại về CRM.
  - **Chặn triệt để mọi kênh làm phiền nhưng vẫn giữ tin nhắn realtime**: Tự động tắt hoàn toàn tiếng chuông trình duyệt, Popup thông báo máy tính (`Banana-Chat.exe` / `.dmg`) và thông báo đẩy màn hình khóa (**Web Push**); đồng thời đổi huy hiệu chưa đọc của nhóm tắt tiếng sang màu xám trung tính và **loại trừ khỏi con số đỏ `99+` trên thanh Topbar** để nhân viên tập trung tuyệt đối vào khách hàng thật.
- **Đồng bộ & lọc Nhóm Zalo theo Tag Phân loại điện thoại khi Gửi hàng loạt (`broadcast-service.ts`, `BroadcastView.vue`, `chat-routes.ts`)**:
  - Nối dữ liệu nhãn Phân loại Zalo đồng bộ từ điện thoại (`zalo_labels.conversations[]`) trực tiếp vào danh sách **Nhóm Zalo** trên cả cột hội thoại lẫn hộp chọn Nhóm của màn **Gửi hàng loạt**, kèm thanh chip **`📱 Tag Zalo ĐT`** cho phép lọc và tích chọn toàn bộ nhóm thuộc cùng 1 tệp (VD: *Nhóm Sỉ*, *Đại lý*, *CTV*) chỉ bằng 1 cú nhấp chuột.

---

## [1.2.4] - 2026-12-02

### Improved — Tích Hợp Chính Thức Khung `AI Chăm Sóc` & `Kho CRM` Bản Gọn + Đưa Nút `🤖 AI Trực` Lên Thanh Top Navbar
- **Đồng nhất `warehouse-crm-widget.js` đa miền vào kho mã nguồn chính (`frontend/public/assets/warehouse-crm-widget.js`, `frontend/index.html`, `DefaultLayout.vue`)**:
  - Đưa nút điều khiển **`🤖 AI Trực (X/Y)`** vào khe riêng **`#banana-topnav-ai-slot`** ngay trên thanh **Top Navbar màu tối** (cạnh ô Tìm kiếm), chấm dứt hoàn toàn tình trạng nút nổi góc dưới trái che khuất dòng hội thoại cuối cùng trong danh sách.
  - Chuẩn hóa khung **`🤖 AI Chăm sóc`** siêu gọn 4 dòng ở cột phải (Tab `CRM`) kèm xác nhận an toàn khi bấm `🚀 Gửi luôn` trong hội thoại Nhóm, hộp thoại **`🛒 Chốt đơn nhanh`** và khả năng chèn báo giá/nháp trực tiếp vào cả ô soạn tin **Zalo** lẫn **Facebook**.
  - Tự động nhận diện song song giao thức kết nối của cả hai hệ thống (`*.stepwell.vn` → Banana-OS `kimngan.stepwell.vn` + `warehouse.stepwell.vn`, và `*.deta.vn` → Javis AI `ai.deta.vn` + `kho.deta.vn` + đăng nhập một chạm SSO), loại bỏ hoàn toàn việc phải gắn đè `index.html` thủ công gây lệch mã hash khi nâng cấp phiên bản.

---

## [1.2.3] - 2026-12-02

### Added — Nâng Cấp Gửi Hàng Loạt Zalo Lên 3 Chế Độ Đối Tượng Rõ Ràng (`Chỉ Cá Nhân` · `Chỉ Nhóm Zalo` · `Cả Cá Nhân & Nhóm`) + Bảng Tích Chọn Từng Nhóm
- **Tách bạch 3 chế độ chọn đối tượng trong tạo chiến dịch gửi hàng loạt (`BroadcastView.vue`, `broadcast-service.ts`, `broadcast-routes.ts`, `20261202123000_broadcast_target_mode_and_groups`)**:
  - **`👤 Chỉ khách cá nhân`**: Chỉ gửi đến danh sách bạn bè / khách hàng 1-1 theo bộ lọc Nhãn Zalo, Tag CRM, Trạng thái, Giới tính.
  - **`👥 Chỉ Nhóm Zalo`**: Cho phép tạo chiến dịch **chỉ đăng tin/bộ ảnh vào các nhóm sỉ, đại lý, CTV được tích chọn**, tách biệt hoàn toàn khỏi bạn bè 1-1 và tránh 100% rủi ro gửi nhầm vào nhóm nội bộ/gia đình.
  - **`🌐 Cả cá nhân & Nhóm`**: Gửi kết hợp cả tệp khách cá nhân lẫn danh sách nhóm Zalo được chỉ định.
- **Bảng tìm kiếm, đồng bộ trực tiếp & kiểm tra quyền chat Nhóm Zalo (`GET /api/v1/broadcast/groups`)**:
  - Bổ sung nút **`Đồng bộ nhóm từ Zalo`** kéo trực tiếp toàn bộ nhóm đang tham gia qua Zalo SDK (kể cả nhóm mới tham gia chưa từng phát sinh tin nhắn trên CRM), kèm ô tìm nhanh theo từ khóa tên nhóm (VD: *"Sỉ"*, *"Đại lý"*) và nút **`+ Chọn các nhóm đang lọc`** 1-chạm.
  - Tự động nhận diện các nhóm cộng đồng khóa quyền nhắn tin của thành viên (`lockSendMsg` khi tài khoản không phải Trưởng/Phó nhóm) để gắn nhãn **`🔒 Khóa chat`** và loại trừ tự động.

---

## [1.2.2] - 2026-12-02

### Fixed & Added — Khắc Phục Triệt Để Lỗi Gửi Hàng Loạt Text + Bộ Ảnh Zalo & Bổ Sung Hộp "Phạm Vi Xem" Đa Fanpage Chuẩn Zalo Cho Facebook
- **Khắc phục triệt để lỗi gửi hàng loạt Text kèm nhiều ảnh trên Zalo bị thiếu ảnh hoặc mất chữ (`zalo-reliable-send.ts`, `zalo-listener-factory.ts`, `broadcast-service.ts`, `birthday-cron.ts`, `sequence-queue.ts`, `BroadcastView.vue`)**:
  - **Chấm dứt lỗi "Chỉ nhận chữ, mất sạch ảnh"**: Thay thế cơ chế đẩy đồng thời 14 ảnh không giới hạn (`Promise.all` `nretry=0`) bằng bộ tải phân tầng **Staged Pre-Upload** (tải trước toàn bộ ảnh theo từng đợt 3 file/lần kèm tự động thử lại 3 lần khi đứt kết nối `fetch failed` **trước khi** phát tin nhắn chữ; nếu khách chặn tin nhắn sẽ báo lỗi sạch ngay từ đầu, không bao giờ gửi lọt nửa tin). Với 1 ảnh lẻ, tự động đính kèm chữ trực tiếp vào gói ảnh (`desc`) trong 1 lần gửi nguyên tử.
  - **Chấm dứt lỗi "Chỉ nhận 14 ảnh, mất sạch chữ" (Zalo chặn ngầm chống spam)**: Bổ sung cơ chế biến thiên vi điểm Unicode vô hình tại ranh giới từ (`diversifyZaloBulkText` — hiển thị giống hệt 100% với mắt người nhưng mỗi khách mang mã băm riêng biệt), giãn nhịp an toàn có độ trễ ngẫu nhiên tự nhiên, tự động nghỉ giải lao 75 giây sau mỗi 12 khách liên tiếp trên từng nick và **xác thực phản hồi WebSocket `selfListen` thật** (`waitForZaloSelfTextEcho`) để tự động nghỉ hạ nhiệt & gửi bù chữ nếu bị Zalo nuốt ngầm.
- **Đồng bộ Hộp `PHẠM VI XEM` (Tích chọn đa Fanpage) & Bộ lọc phân loại hội thoại chuẩn Zalo trong `Chat Facebook` (`FacebookChatView.vue`, `chat-routes.ts`)**:
  - Bổ sung hộp **`PHẠM VI XEM`** đồng nhất giao diện với `Chat Zalo`: cho phép tích chọn xem gộp **nhiều Fanpage / kênh Facebook cùng lúc** (hoặc bấm `Chỉ xem` 1 trang, tự lưu nhớ cấu hình theo trình duyệt) kèm thanh cảnh báo cam khi có tin chưa đọc ở các Fanpage nằm ngoài phạm vi đang lọc (`outOfScopeUnread`).
  - Nâng cấp trọn bộ lọc phân loại hội thoại gồm 4 ô chỉ số trực quan (**`Chưa đọc`**, **`Đã đọc`**, **`Chưa rep`**, **`Còn 24h`** — cho phép kết hợp `Đã đọc + Chưa rep` để rà khách đã xem nhưng quên phản hồi), 4 tab phân vùng (**`Tất Cả / Fanpage / Cá nhân / Ưu tiên`**), thanh lọc nhanh theo **Nhãn KH**, đổi chiều sắp xếp (**`Mới nhất lên trên / Chưa đọc lên trên`**) và menu chuột phải trên từng hội thoại (**Đánh dấu đã đọc/chưa đọc**, **Chuyển vào tab Ưu tiên**).

---

## [1.2.1] - 2026-11-30

### Added — Ứng Dụng Máy Tính Cho macOS (`Banana-Chat.dmg` Universal) & Tự Động Nhận Diện Hệ Điều Hành Trên Web
- **Ra mắt phiên bản gốc cho macOS (`Banana-Chat.dmg` — Universal hỗ trợ cả Apple Silicon M1–M4 & Intel) (`desktop/src-tauri/src/main.rs`, `tauri.conf.json`, `Info.plist`, `icons/icon.icns`)**:
  - Tích hợp biểu tượng trên thanh **Menu Bar macOS**, tự động mở lại từ thanh **Dock** (`RunEvent::Reopen`), chuông thông báo gốc qua `/usr/bin/afplay`, Popup thông báo góc trên bên phải chuẩn macOS và lưu cấu hình tại `~/Library/Application Support/vn.banana.chat.crm/`.
  - Hỗ trợ phím tắt toàn cục **`Option + Z`** / **`Cmd + Shift + Z`** (mở bàn trực) và **`Option + M`** / **`Cmd + Shift + M`** (mở cửa sổ Messenger Cá nhân E2EE & Nghe gọi kèm quyền Micro/Camera `Info.plist`).
- **Tự động nhận diện hệ điều hành máy khách (`Windows` vs `macOS`) tại mọi điểm tải trên Web (`desktop-download.ts`, `DefaultLayout.vue`, `SettingsLayout.vue`, `SystemUpdatePage.vue`, `PersonalAccountPage.vue`, `FacebookPagesSettings.vue`)**:
  - Người dùng mở Web trên **MacBook / iMac** tự động nhận nút **`🍎 Tải App cho macOS (.dmg)`**; mở trên **Windows** tự động nhận nút **`Tải App cho Windows (.exe)`**, đồng thời luôn có liên kết phụ để tải chéo bản còn lại cho đồng nghiệp.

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

## Lịch sử upstream (locphamnguyen/ZaloCRM)

> Các tag `v1.x`–`v3.4.0` bên dưới là **lịch sử upstream** trước khi phát triển độc lập **Banana Chat**.

## [3.4.0] - 2026-06-20

Đợt cập nhật lớn: **giao diện mới** + **Dashboard mới**, **nâng cao bảo mật**, **quét nhóm Zalo**, **bộ báo cáo mới**, **cầu Zalo ↔ Telegram**, **độ tin cậy chat**, và chuyển sang **mã nguồn mở AGPL-3.0**.

### Added — Tính năng mới
- **Giao diện mới** — redesign toàn diện UI (layout, theme sáng/tối, responsive desktop/mobile).
- **Giao diện Dashboard mới** — trang điều hành thiết kế lại, biểu đồ + KPI trực quan hơn.
- **Nâng cao bảo mật** — access token ngắn + **refresh token rotation**, CSP + security headers, RBAC phòng ban/đội nhóm, audit log, Privacy PIN.
- **Quét nhóm Zalo** — quét nhóm & danh sách thành viên (GroupMember/GroupScan) bằng worker nền, trong menu Marketing.
- **Bộ báo cáo mới** — Tổng quan điều hành · Vận hành Nick Zalo · Hiệu suất Sale & Team · Tương tác khách hàng · Audit & Sức khoẻ hệ thống · **Phân tích nâng cao**.
- **API hoàn chỉnh cho ZCRM Mobile App** — bộ REST API đầy đủ (auth, chat, contacts, lịch hẹn, báo cáo, push) phục vụ ứng dụng di động.
- **Cầu Zalo ↔ Telegram** — mirror tin nhắn **2 chiều** (vào/ra) + **media** (ảnh/video/audio/file, giữ tên file gốc), realtime + badge, chống lặp theo `msgId`.
- **Chuông "đang theo dõi"** sau tên khách ở cột 2 chat (đồng bộ 3 nơi).
- **Chat "Phạm vi làm việc":** scope trở thành điều kiện LOAD; mỗi lần gắn 1 card + nhóm "đã xong" thu gọn.
- **Template:** mở rộng 8 biến cá nhân hóa.
- **AI:** quản lý API key + model provider trên giao diện (per-org).
- **Media:** hiển thị nguồn nick/sale + metadata + bảng review tag khi gửi.
- **API:** Public REST API (X-API-Key) + tài liệu API (vi/en + Postman collection).

### Changed — Thay đổi / Giao diện
- **Giấy phép → AGPL-3.0:** relicense sang GNU AGPL-3.0 (copyleft + §13 SaaS source-disclosure) + **dual-license thương mại** + điều khoản **trademark "ZCRM"**; SPDX header trên toàn bộ file nguồn; thêm CONTRIBUTING + DCO; link **"Mã nguồn"** ở trang login (tuân thủ §13).
- Hồ sơ KH dùng tag per-nick (TagV2); nút Hồ sơ ở trang Bạn bè mở popup.
- Bộ nhận diện ZCRM mới (logo monochrome, design system) + user guide + quick start (quản trị/nhân viên).

### Fixed — Sửa lỗi
- **clamav** image tag `1.3` → `1.4` (tag 1.3 không tồn tại trên Docker Hub).
- **Build:** sửa `@import` CSS trỏ sai sau khi di chuyển `airtable.css` (chỉ lộ ở `vite build`).
- **Privacy:** chặn blur `▒` ăn vào data — tên KH không bị ghi đè bằng `▒▒▒▒`.
- **Chat:** bấm avatar/tên KH báo "Không tải được thông tin user" (per-account UID); badge "tin ở nick khác" gọn 1 dòng.
- **Gửi tin (advance):** toast đỏ → vàng + báo đúng lý do; sửa báo "đã gửi" sai khi tin chưa đi + promote nhầm job mồ côi.
- **Realtime/Socket:** tự hồi socket khi treo lâu (token 15' hết hạn).

---

## Lịch sử upstream (locphamnguyen/ZaloCRM)

## v3.3.4 — 06/06/2026

> Bản phát hành tài liệu — không thay đổi code runtime. Bổ sung tài liệu kiến trúc, API và thiết kế tích hợp TCRM.

### Added

- **Tài liệu kiến trúc source code** (`docs/system-architecture.md`): sơ đồ tổng quan Frontend ↔ Backend ↔ dịch vụ ngoài, luồng khởi động `app.ts`, 20 module nghiệp vụ, kiến trúc Plugin Host (13 core plugin), `ZaloAccountPool`, webhook OUTGOING — kèm 8 sơ đồ Mermaid.
- **Tài liệu kiến trúc database** (`docs/database-architecture.md`): 64 model, mô hình danh tính Zalo 3 lớp (`ZaloAccount ↔ Friend ↔ Contact`), ER diagram lõi, phân nhóm 8 miền, vòng đời dữ liệu khi có tin nhắn.
- **Tài liệu API đầy đủ** (`docs/api-documentation.md` + bản tiếng Việt `docs/api-documentation-vi.md`): 19 nhóm endpoint, xác thực JWT, rate limit, webhook & WebSocket events.
- **Postman collection** (`postman-collection.json`): document chi tiết cho cả 19 nhóm; request **Login** tự lưu `token → {{TOKEN}}`, `orgId`, `userId`; hướng dẫn lấy `{{CONVERSATION_ID}}` và `{{ZALO_ACCOUNT_ID}}`.
- **Thiết kế tích hợp TCRM** (`plans/260605-2128-tcrm-webhook-receiver/`): nhận tin nhắn Zalo real-time qua webhook `message.received`, map qua `conversationId` + `senderUid`, idempotency theo `messageId`. Xác nhận ảnh/file đẩy được ngay MVP — URL media đã mirror sẵn vào `content` và public tải được (`docker-compose.yml` đặt bucket `anonymous download`).
- **Tài liệu hướng dẫn agent** (`CLAUDE.md`, `AGENTS.md`) và skill GitNexus (`.claude/skills/gitnexus/`).

## v3.3.3 — 28/05/2026

### Fixed

- **Tag Zalo Native không push qua Zalo SDK**: TagCrmBar khi user pick tag `managedBy='zalo_sync'` chỉ ghi vào `Contact.tags` qua `PUT /contacts/:id/tags` — không gọi Zalo SDK. Reload mất tag vì display logic chỉ lấy "🔵 X" từ `Friend.crmTagsPerNick`. Fix: route Zalo tags qua `POST /zalo-accounts/:id/labels/assign-thread` để push thật qua SDK, single-select per thread, null = unassign.
- **Filter tag Zalo Native trong sidebar lọc sai (0 kết quả)**: backend dùng pattern Prisma sai `zaloLabels: { path: ['$[*].name'], array_contains: [name] }` → silently trả 0 rows. Đổi sang `zaloLabels: { array_contains: [{ name }] }` (translates `jsonb @>` containment). Áp dụng cho cả filter `zaloLabels` riêng và filter `tags` thống nhất.
- **Tag Zalo Native không hiển thị trên conversation list + tag-crm-bar**: sync logic chỉ add mirror "🔵 X" cho `addedLabels` diff. Legacy data: friend có `zaloLabels` từ trước → sync lại thấy `addedLabels=[]` → không backfill mirror → 41/74 friends bị empty `crmTagsPerNick`. Fix: rebuild mirror from scratch mỗi sync — strip toàn bộ "🔵 ..." cũ, add lại cho TẤT CẢ labels hiện tại. Idempotent + self-healing. Kèm SQL backfill 74 friends.
- **Trang `/settings/rbac/users` thiếu nút "Thêm nhân viên"**: RBAC redesign vô tình bỏ nút tạo từ `UserManagement.vue` cũ. Khôi phục nút ở góc phải hero (owner/admin only) + dialog tạo nhân viên (họ tên, email, mật khẩu, vai trò). Dùng `useUsers().createUser` có sẵn.

## v3.3.2 — 28/05/2026

### Fixed
- **Ngắt kết nối nick Zalo không hiệu lực**: thêm `manuallyDisabled` Set trong `ZaloAccountPool` để chặn auto-reconnect sau khi user chủ động disconnect. `onDisconnected` callback và `autoReconnect` đều skip nếu account đã bị disable thủ công. Health check cron 5p + daily refresh + startup reconnect đều filter `status: 'disconnected'` và `archivedAt: null`.
- **Uptime 7d luôn 0%**: bảng `zalo_account_status_log` chưa được apply migration → tạo migration mới + backfill open record cho nick đang connected. Checkpoint cron 5p reconcile drift sau crash.
- **Tin nhắn của nick đã xoá vẫn hiển thị trong /chat**: filter `zaloAccount.archivedAt: null` trong conversations list + counts endpoints.
- **Drawer Chi tiết nick vẫn mở sau khi xoá nick**: tự đóng drawer sau khi xoá thành công.
- **AI Format button không hiện khi paste text**: tách button ra ngoài format toolbar (mặc định ẩn), luôn hiện ở góc phải trên editor khi có text.

### Added
- **Soft-delete nick CRM với 2 mode**:
  - TH1 (không check): chỉ ẩn nick khỏi quản lý, giữ session+zaloUid+data. Quét QR lại → auto-restore nick cũ với toàn bộ chat history.
  - TH2 (check "Xoá toàn bộ dữ liệu..."): clear session+zaloUid, quét QR lại tạo nick CRM mới.
  - Migration `20260528160000_add_zalo_account_archived_at` thêm cột `archived_at` + `purged`.
- **Auto-restore archived account** trên `loginQR`: khi `zaloUid` trùng với nick archived (purged=false) → unarchive + xoá nick tạm + chuyển pool instance.
- **Realtime status refresh**: thêm `onStatusChange` callback trong `use-zalo-accounts` để dashboard `fetchStats()+fetchEnriched()` ngay khi `zalo:connected/disconnected/error/reconnect-failed`.
- **Nick row actions trong chat folder picker**: 4 nút SVG (Sync danh bạ, Sync lịch sử chat, Reconnect, Đăng nhập QR) bên cạnh mỗi nick. Disable theo trạng thái live.
- **Toast notifications thống nhất**: `ToastContainer` chuyển sang góc trên phải, nền trắng + viền trái màu, icon + nút đóng (success/error/warning/info). Áp dụng cho sync danh bạ, sync lịch sử, xoá nick, mọi action errors.

### Changed
- Disable button theo trạng thái nick:
  - Reconnect + Đăng nhập QR: mờ khi `connected`
  - Ngắt kết nối: mờ khi không `connected`
  - Sync lịch sử chat: mờ khi không `connected`
- Backend `DELETE /api/v1/zalo-accounts/:id?purge=true|false` thay vì hard-delete.
- `zalo-scope.ts` filter `archivedAt: null` → nick archived ẩn khỏi mọi dashboard query (org admin + member).

### Dependencies
- Thêm `exceljs` vào frontend (fix build error sau khi remove `xlsx` từ v3.3.1).

## v3.3.1 — 28/05/2026

### Security

- **CRITICAL** Sửa SQL injection trong custom analytics report — `filters.source`/`filters.userId` từ request body bị concat thẳng vào `$queryRawUnsafe`, cho phép UNION-based extraction cross-tenant. Chuyển sang `prisma.$queryRaw` tagged template + `Prisma.sql` bound parameters.
- **CRITICAL** Nâng cấp `fast-jwt` lên 6.2.4 (vá CVE crit-header bypass) và 18 dependency backend khác qua `npm audit fix`. Frontend audit giảm từ 7 → 2 vuln.
- **HIGH** Bắt buộc xác thực trên các endpoint Zalo PII (`/api/v1/zalo-user-info/batch`, `/api/v1/zalo-user-info/:uid`, `/api/v1/zalo-sticker-list`) — trước đây không cần token, cho phép liệt kê số điện thoại/ngày sinh hàng loạt. Giới hạn batch từ 200 → 50 UID.
- **HIGH** Thêm SSRF guard cho webhook URL do org admin cấu hình (`modules/api/webhook-service.ts`) — chặn loopback, RFC1918, link-local (169.254/16), IPv6 ULA/link-local, non-HTTPS. Shared util `ssrf-guard.ts` cũng thay thế regex inline trong `zapier-webhook.ts`.
- **HIGH** Sửa IDOR và email enumeration oracle trong user-routes — member có thể tự đổi `email`/`teamId` của mình để chiếm password-reset. Thêm per-role field allowlist: member chỉ sửa `fullName`; admin thêm `email`+`teamId` (không tự sửa email); owner thêm `role`+`isActive`. Lỗi unique constraint trả về message chung, không lộ email tồn tại.
- **HIGH** Thay thế `xlsx` (SheetJS community, GHSA-4r6h-8v6p-xvw6 prototype pollution + ReDoS, không có bản vá) bằng `exceljs` trong modal import danh sách khách hàng. Lazy-import để giữ bundle nhỏ.
- **HIGH** MinIO: hard-fail khi thiếu `MINIO_ROOT_USER`/`MINIO_ROOT_PASSWORD` trong `.env` thay vì fallback về `minioadmin/minioadmin`.

### Hygiene

- Thêm `.env.bak*` và `.env.*.bak` vào `.gitignore` — ngăn commit nhầm file backup env.

### Upgrade notes

Thêm vào `.env` trước khi `docker compose up`:
```
MINIO_ROOT_USER=<admin-user>
MINIO_ROOT_PASSWORD=<strong-password>
```

## v3.3.0 — 25/05/2026

### Added
- Chuyển tiếp media trong chat: image, video, audio.
- Backfill/mirror ảnh/video inbound từ Zalo CDN sang MinIO/S3/R2.
- Cloudflare R2 config trong `.env.example`.
- Release screenshots tại `docs/release-images/v3.3/`.

### Changed
- Merge upstream `locphamnguyen/main` qua branch `merge/upstream-main-20260525`.
- Chat media pipeline dùng object storage nhất quán hơn cho preview và forward.
- `.env` parser xử lý secret/password có ký tự `#`.

### Fixed
- Fix issue #24: fallback JSON lỗi từ `getFriendOnlines`.
- Fix issue #25: nhận diện message type `webchat`.
- Fix thumbnail video không hiện.
- Fix kéo thả file/hình/video vào màn hình chat bị mất.
- Fix ảnh khách gửi đến còn lưu trực tiếp Zalo CDN thay vì mirror về object storage.

## v3.2.0 — 21/05/2026

### Added
- Lead Scoring Phase 6: signal detector, auto-decay, auto tags, stuck lead dashboard.
- Scoring settings tại `/settings/crm/scoring`.
- Scripts hỗ trợ Phase 7 runner và setup test data.

### Changed
- Appointments, Friends, Zalo Accounts, Settings layout được redesign.
- Zalo Labels auto-sync khi connect/reconnect.
- Contact touch-profile endpoint bổ sung thông tin từ SDK khi mở conversation.

## v3.1.2 — 04/2026

### Fixed
- Sửa lỗi nhỏ sau v3.1 về đồng bộ, UI và ổn định listener.
- Cải thiện backfill DM history và xử lý duplicate contact.

## v3.1.1 — 04/2026

### Fixed
- Sửa lỗi phát sinh trong luồng tag/note/label.
- Cải thiện fallback AI parse khi quota provider bị giới hạn.

## v3.1.0 — 04/2026

### Added
- CRM Tag system riêng trong Settings.
- Notes thread trong hồ sơ khách hàng.
- Zalo Labels 2-way sync.
- DM history backfill endpoint và nút đồng bộ trong UI.
- DuplicateReviewDialog để rà soát/gộp khách hàng trùng.

### Changed
- Phone normalization theo `phoneNormalized`.
- Contact resolving ưu tiên key chuẩn hơn.

## v3.0.0 — 2026

### Added
- Chat attachments qua MinIO/S3: hình ảnh, video, file.
- Video player inline trong bubble.
- Friend model và FriendshipAttempt.
- Reaction multi-emoji đồng bộ hai chiều Zalo ↔ CRM.
- Sticker animated render qua proxy.
- Bank/QR card render theo style Zalo.
- Zalo user info popup.
- Contact merge theo Zalo globalId.
- Proxy per-account UI.

### Changed
- Redesign Chat, Contacts, Friends theo Smax style.
- Bổ sung Redis và object storage vào stack Docker.

### Fixed
- Fix duplicate message do shape `sendResult.message.msgId`.
- Fix image preview rỗng sau upload attachment.
- Fix reply preview attachment hiện raw JSON.
- Fix mention tô lố vùng text.

## v2.1 — 16/04/2026

### Added
- Tab "Khác" cho hội thoại không quan trọng.
- Tên khách hàng 2 lớp: CRM Name + Zalo Name.
- Bộ lọc hội thoại: chưa đọc, chưa trả lời, thời gian, tag.
- Quick template bằng phím `/`.
- Đồng bộ 50 tin nhắn cũ và selfListen dedup.

### Fixed
- Fix tên "Unknown".
- Fix PWA setup.
- Fix tin nhắn trùng khi gửi.

## v2.0.0 — 31/03/2026

### Added
- AI Assistant: gợi ý trả lời, tóm tắt, phân tích cảm xúc.
- Integration Hub: Google Sheets, Telegram, Facebook, Zapier.
- Mobile PWA.
- Contact Intelligence: gộp trùng, lead scoring, auto-tag.
- Advanced Analytics.
- Multi-provider AI: Anthropic, OpenAI, Gemini, Qwen, Kimi.
- Proxy per-account.

### Fixed
- Loại bỏ một số trường hợp tin nhắn hiển thị trùng.

## v1.0.0 — Khởi tạo

### Added
- Quản lý nhiều tài khoản Zalo cá nhân.
- Đăng nhập QR và tự reconnect.
- Chat real-time, gửi/nhận tin nhắn, ảnh, file, sticker, nhóm chat.
- Quản lý khách hàng theo pipeline.
- Lịch hẹn, dashboard, báo cáo Excel.
- Phân quyền Owner/Admin/Member.
- Public REST API và webhook.
- Chống block Zalo bằng giới hạn gửi và cảnh báo tốc độ.
- Tìm kiếm toàn hệ thống.
- Theme tối/sáng.
