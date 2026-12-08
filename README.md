<div align="center">
  <img src="tools/release/icons/icon_256x256.png" alt="Max Voice Clone" width="180" height="180">
  <h1>Max Voice Clone</h1>
  <p><strong>Nhân bản giọng nói của chính bạn ngay trên máy tính: gõ văn bản tiếng Việt (và khoảng 60 ngôn ngữ khác)
  rồi nghe đọc bằng giọng của bạn.</strong></p>
  <p>
    <a href="https://github.com/alltoolsmax/Max-Voice-Clone/releases/latest"><img src="https://img.shields.io/github/v/release/alltoolsmax/Max-Voice-Clone?label=phi%C3%AAn%20b%E1%BA%A3n&color=8b6cff" alt="Phiên bản mới nhất"></a>
    <a href="https://github.com/alltoolsmax/Max-Voice-Clone/releases"><img src="https://img.shields.io/github/downloads/alltoolsmax/Max-Voice-Clone/total?label=l%C6%B0%E1%BB%A3t%20t%E1%BA%A3i" alt="Lượt tải"></a>
  </p>
  <p><a href="https://github.com/alltoolsmax/Max-Voice-Clone/releases/latest"><strong>⬇️ Tải bản cài mới nhất</strong></a></p>
</div>

**Max Voice Clone** do **Mr. Huỳnh** phát triển và Việt hoá, dựa trên mã nguồn mở của
[tarpetos](https://github.com/tarpetos) (giấy phép PolyForm Noncommercial 1.0.0).

Mọi thứ chạy trên máy của bạn: bản ghi âm, mô hình giọng và giọng nói tạo ra **không bao giờ bị tải lên mạng**.

## Tính năng

| Tính năng | Mô tả |
| --- | --- |
| **Ghi âm giọng** | Kéo thả file ghi âm có sẵn, hoặc đọc bài mẫu tiếng Việt trên màn hình: **Nhanh** (~1 phút, dùng ngay), **Chuẩn** (~6–7 phút) hoặc **Chuyên sâu** (~15–20 phút). |
| **Kiểm tra chất lượng** | Mỗi lượt thu được chấm ngay: quá nhỏ, bị rè, ồn nền… để bạn thu lại trước khi huấn luyện. |
| **Huấn luyện một nút bấm** | Bấm **Huấn luyện** để giọng giống bạn hơn (RVC). Có tiến độ và thời gian còn lại. |
| **Đọc văn bản** | Gõ văn bản, bấm đọc. Đoạn dài được chia nhỏ và phát ngay khi đoạn đầu xong. |
| **Sách nói** | Mở EPUB, DOCX, PDF, TXT… và đọc thành sách nói, mỗi chương một file, có thể dùng nhiều giọng nhân vật. |
| **Lồng tiếng video** | Dịch và lồng tiếng video bằng giọng của bạn, giữ nguyên nhạc nền và hiệu ứng. |
| **Giọng bản xứ** | Đọc tiếng Anh không bị lơ lớ dù bạn thu mẫu bằng tiếng Việt. |
| **API và MCP** | Cho phép phần mềm khác và trợ lý AI (Claude…) dùng giọng của bạn qua API cục bộ. |
| **Riêng tư** | Không tài khoản, không đám mây: bản ghi và giọng nói không rời khỏi máy. App chỉ gửi mã máy đã băm và số phiên bản để đếm số máy và kiểm tra bản cập nhật. |

## Yêu cầu máy

| | |
| --- | --- |
| **Card đồ họa** | NVIDIA từ **8 GB VRAM** trở lên (khuyến nghị). Không có GPU vẫn chạy nhưng rất chậm. |
| **RAM** | 16 GB trở lên. |
| **Ổ đĩa** | Khoảng **13 GB** (chỉ đọc văn bản) đến **33 GB** (đầy đủ: huấn luyện, lồng tiếng, giọng bản xứ). |
| **Hệ điều hành** | Windows 10/11 x64, Linux x64, macOS Apple Silicon (M1 trở lên). |

## Cài đặt

1. Tải bản cài trong [trang phát hành](https://github.com/alltoolsmax/Max-Voice-Clone/releases/latest):
   Windows `MaxVoiceClone_..._x64-setup.exe`, macOS `.dmg`, Linux `.AppImage` / `.deb`.
2. Windows có thể hiện cảnh báo SmartScreen vì bản cài chưa ký số: bấm **More info → Run anyway**.
3. Mở Max Voice Clone, chọn thư mục cài (nên chọn ổ còn trống nhiều), chọn thành phần rồi bấm cài đặt.
4. Vào **Ghi âm** để tạo giọng, rồi sang **Đọc văn bản** để nghe thử.

> Muốn chuyển thư mục dữ liệu sang ổ khác? Dùng **Cài đặt → Thư mục dữ liệu** trong app, không chép tay.

## Sử dụng có trách nhiệm

- **Chỉ nhân bản giọng của chính bạn**, hoặc giọng của người đã đồng ý rõ ràng.
- **Không** dùng để mạo danh, lừa đảo, giả giọng người khác.
- **Chỉ dùng phi thương mại** (xem phần giấy phép bên dưới).

## Giấy phép và ghi công

- Dựa trên mã nguồn của [tarpetos](https://github.com/tarpetos) — Copyright 2026 tarpetos, theo giấy phép
  [PolyForm Noncommercial 1.0.0](LICENSE.md). Max Voice Clone là tác phẩm phái sinh, giữ nguyên giấy phép đó:
  **được dùng, sửa và chia sẻ miễn phí cho mục đích phi thương mại; không được bán hay dùng để kiếm tiền.**
- Trọng số mô hình OmniVoice và NLLB-200 theo giấy phép CC BY-NC 4.0 (phi thương mại).
  Danh sách đầy đủ: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Miễn trừ trách nhiệm: [DISCLAIMER.md](DISCLAIMER.md).

Phần của Mr. Huỳnh: tên và logo Max Voice Clone, giao diện và bộ cài tiếng Việt, màu giao diện, đóng gói và phát hành.

## Liên hệ

**Huỳnh Xuyên Sơn (Mr. Huỳnh)**

- Website: [mrhuynh.net](https://mrhuynh.net) · Email: info@mrhuynh.net
- Zalo: [0979 007 367](https://zalo.me/0979007367) · Telegram: [@mrhuynh1985](https://t.me/mrhuynh1985)
- Facebook: [mr.huynhxuyenson](https://www.facebook.com/mr.huynhxuyenson) ·
  TikTok: [@huynhxuyenson](https://tiktok.com/@huynhxuyenson) ·
  YouTube: [Kênh Mr. Huỳnh](https://www.youtube.com/channel/UCwSbzgfgu1iMfOR__AB4QGQ)
