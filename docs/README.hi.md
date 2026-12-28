# HomePod for Windows

एक हल्का, ओपन-सोर्स और स्टैंडअलोन Windows डेस्कटॉप ऐप (`HomePodForWindows.exe`), जिसे शुद्ध Rust में लिखा गया है ताकि स्थानीय Wi-Fi पर Windows पीसी सिस्टम ऑडियो (Spotify, ब्राउज़र, गेम, Discord आदि) को AirPlay/RAOP स्पीकर पर वायरलेस रूप से स्ट्रीम किया जा सके।

🌐 **[वेबसाइट और डाउनलोड](https://ishanp8761.github.io/homepod-for-windows/)**

- **कोई क्लाउड निर्भरता नहीं, कोई टेलीमेट्री नहीं, कोई विज्ञापन नहीं**
- **कोई बाहरी रनटाइम नहीं** (Electron, Node.js, Python या iTunes की आवश्यकता नहीं)
- **एकल नेटिव Windows बाइनरी** — Windows 11 डार्क/लाइट थीम और सिस्टम ट्रे एकीकरण के साथ

> **अस्वीकरण:** "Apple", "HomePod", "HomePod mini" और "AirPlay" Apple Inc. के ट्रेडमार्क हैं। यह प्रोजेक्ट स्वतंत्र ओपन-सोर्स सॉफ़्टवेयर है और **Apple Inc. से संबद्ध नहीं है।**

---

## त्वरित शुरुआत (3 चरण)

1. [वेबसाइट](https://ishanp8761.github.io/homepod-for-windows/) या [Releases](https://github.com/ishanp8761/homepod-for-windows/releases) से **`HomePodForWindows.exe`** डाउनलोड करें।
2. अपने स्पीकर वाले ही Wi-Fi नेटवर्क पर इसे डबल-क्लिक करके खोलें।
3. **Speakers** टैब में अपना स्पीकर चुनें और **Connect** पर क्लिक करें।

मदद चाहिए? [FAQ](FAQ.md) देखें।

---

## प्रोटोकॉल संगतता (AirPlay / RAOP)

Apple **AirPlay 2** मालिकाना HomeKit Accessory Protocol (HAP) पेयरिंग/एन्क्रिप्शन और FairPlay प्रमाणीकरण का उपयोग करता है। **`v1.1.0` शुद्ध Rust में मानक AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) सेंडर लागू करता है।**

| डिवाइस | प्रोटोकॉल | v1.1.0 स्थिति | नोट्स |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | समर्थित | mDNS या मैनुअल IP (`5000`/`7000`) से सीधे काम करता है। |
| **AirPort Express** / AirPlay 1 स्पीकर | RAOP (AirPlay 1) | समर्थित | ALAC या PCM L16 के साथ कार्य करता है। |
| **OwnTone / AirPlay 1 रिसीवर** | RAOP (AirPlay 1) | समर्थित | मानक RTSP/RTP/ALAC हैंडशेक। |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **सीमित** | आधुनिक फ़र्मवेयर RAOP को `403 Forbidden` से अस्वीकार कर सकता है। |
| **HomePod स्टीरियो पेयर / मल्टी-रूम** | AirPlay 2 (PTP + HAP) | v1.1.0 में समर्थित नहीं | PTP सिंक और HAP एन्क्रिप्शन की आवश्यकता होती है। |

---

## स्रोत कोड से बिल्ड करें

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

कम्पाइल की गई बाइनरी `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe` पर उपलब्ध होती है।

## लाइसेंस

MIT लाइसेंस — देखें [LICENSE](../LICENSE) और [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)।

---

> **v1.5.0+ (2027 भर सक्रिय रूप से अपडेट):** ऑटोमैटिक फ़ॉलबैक के साथ डुअल AirPlay 2 + AirPlay 1 (RAOP) आर्किटेक्चर, स्लीप/वेक रिकवरी, प्रति-ऐप ऑडियो रूटिंग, वॉल्यूम/मीडिया की सिंक और 8 भाषाओं (EN, ES, FR, DE, RU, HI, ZH-CN, JA) वाला Windows इंस्टॉलर शामिल है।
