# HomePod for Windows

تطبيق سطح مكتب خفيف الوزن ومفتوح المصدر ومستقل لنظام Windows (`HomePodForWindows.exe`)، مكتوب بلغة Rust الخالصة لبث صوت نظام Windows (Spotify والمتصفحات والألعاب وDiscord وغيرها) لاسلكياً إلى مكبرات صوت AirPlay/RAOP عبر شبكة Wi-Fi المحلية.

🌐 **[الموقع الإلكتروني والتنزيل](https://ishanp8761.github.io/homepod-for-windows/)**

- **لا اعتماديات سحابية، لا تتبع، لا إعلانات**
- **لا بيئات تشغيل خارجية** (بدون Electron أو Node.js أو Python أو iTunes)
- **ملف تنفيذي أصلي واحد لنظام Windows** بمظهر Windows 11 الفاتح/الداكن وتكامل مع علبة النظام

> **إخلاء مسؤولية:** تُعد "Apple" و"HomePod" و"HomePod mini" و"AirPlay" علامات تجارية لشركة Apple Inc. هذا المشروع برنامج مستقل مفتوح المصدر و**غير تابع لشركة Apple Inc.**

---

## البدء السريع (3 خطوات)

1. نزّل **`HomePodForWindows.exe`** من [الموقع الإلكتروني](https://ishanp8761.github.io/homepod-for-windows/) أو [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. انقر نقراً مزدوجاً لفتحه (على نفس شبكة Wi-Fi الخاصة بمكبر الصوت).
3. اختر مكبر الصوت من تبويب **Speakers** وانقر على **Connect**.

تحتاج مساعدة؟ راجع [الأسئلة الشائعة (FAQ)](FAQ.md).

---

## توافق البروتوكولات (AirPlay / RAOP)

يستخدم **AirPlay 2** من Apple اقتران/تشفير HomeKit Accessory Protocol (HAP) ومصادقة FairPlay. **`v1.5.0` ينفذ مرسل AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) بلغة Rust الخالصة.**

| الجهاز | البروتوكول | حالة v1.5.0 | ملاحظات |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | مدعوم | يعمل عبر mDNS أو عنوان IP يدوي (`5000`/`7000`). |
| **AirPort Express** / مكبرات AirPlay 1 | RAOP (AirPlay 1) | مدعوم | يعمل مع ALAC أو PCM L16. |
| **OwnTone / مستقبلات AirPlay 1** | RAOP (AirPlay 1) | مدعوم | مصافحة قياسية RTSP/RTP/ALAC. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **محدود** | قد يرفض البرنامج الثابت الحديث RAOP بخطأ `403 Forbidden`. |
| **أزواج HomePod الاستريو / الغرف المتعددة** | AirPlay 2 (PTP + HAP) | غير مدعوم في v1.5.0 | يتطلب مزامنة PTP وتشفير HAP. |

---

## البناء من المصدر

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

يوجد الملف التنفيذي الناتج في `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## الترخيص

ترخيص MIT — راجع [LICENSE](../LICENSE) و[THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

---

> **الإصدار v1.5.0+ (تحديثات مستمرة خلال 2027):** يتضمن بنية AirPlay 2 + AirPlay 1 (RAOP) المزدوجة مع الرجوع التلقائي، واستعادة الاتصال بعد السكون/الاستيقاظ، وتوجيه الصوت لكل تطبيق، ومزامنة أزرار الوسائط ومستوى الصوت، ومثبّت Windows بـ 8 لغات (الإنجليزية والإسبانية والفرنسية والألمانية والروسية والهندية والصينية واليابانية).
