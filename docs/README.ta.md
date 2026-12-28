# HomePod for Windows

உள்ளூர் Wi-Fi வழியாக Windows PC சிஸ்டம் ஆடியோவை (Spotify, உலாவிகள், கேம்கள், Discord போன்றவை) AirPlay/RAOP ஸ்பீக்கர்களுக்கு வயர்லெஸ் மூலம் ஸ்ட்ரீம் செய்யும் இலகுவான, திறந்த மூல Windows செயலி (`HomePodForWindows.exe`).

🌐 **[இணையதளம் & பதிவிறக்கம்](https://ishanp8761.github.io/homepod-for-windows/)**

- **கிளவுட் சார்பு இல்லை, டெலிமெட்ரி இல்லை, விளம்பரங்கள் இல்லை**
- **வெளிப்புற ரன்டைம்கள் தேவையில்லை** (Electron, Node.js, Python அல்லது iTunes இல்லை)
- **ஒற்றை நேட்டிவ் Windows கோப்பு** — Windows 11 லைட்/டார்க் தீம் & சிஸ்டம் ட்ரே

> **குறிப்பு:** "Apple", "HomePod", "HomePod mini" மற்றும் "AirPlay" ஆகியவை Apple Inc. இன் வர்த்தக முத்திரைகள். இந்தத் திட்டம் சுயாதீனமான திறந்த மூல மென்பொருள் மற்றும் **Apple Inc. உடன் இணைக்கப்படவில்லை.**

---

## விரைவு தொடக்கம் (3 படிகள்)

1. [இணையதளம்](https://ishanp8761.github.io/homepod-for-windows/) அல்லது [Releases](https://github.com/ishanp8761/homepod-for-windows/releases) இலிருந்து **`HomePodForWindows.exe`** பதிவிறக்கவும்.
2. உங்கள் ஸ்பீக்கர் உள்ள அதே Wi-Fi நெட்வொர்க்கில் திறக்கவும்.
3. **Speakers** தாவலில் உங்கள் ஸ்பீக்கரைத் தேர்ந்தெடுத்து **Connect** கிளிக் செய்யவும்.

உதவி தேவையா? [FAQ](FAQ.md) பார்க்கவும்.

---

## புரோட்டோகால் இணக்கத்தன்மை (AirPlay / RAOP)

`v1.5.0` தானியங்கி ஃபால்பேக்குடன் இரட்டை **AirPlay 2 + AirPlay 1 (RAOP)** கட்டமைப்பு, ஸ்லீப்/வேக் மீட்பு, ஆப்-வாரி ஆடியோ ரூட்டிங் மற்றும் வால்யூம்/மீடியா விசை ஒத்திசைவை வழங்குகிறது.

| சாதனம் | புரோட்டோகால் | v1.5.0 நிலை |
| --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | ஆதரிக்கப்படுகிறது |
| **AirPort Express** / AirPlay 1 ஸ்பீக்கர்கள் | RAOP (AirPlay 1) | ஆதரிக்கப்படுகிறது |
| **OwnTone / AirPlay 1 ரிசீவர்கள்** | RAOP (AirPlay 1) | ஆதரிக்கப்படுகிறது |
| **Apple HomePod / HomePod mini** | AirPlay 2 (HAP / FairPlay) | **வரம்புக்குட்பட்டது** |

---

## உரிமம்

MIT உரிமம் — [LICENSE](../LICENSE) மற்றும் [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) பார்க்கவும்.
