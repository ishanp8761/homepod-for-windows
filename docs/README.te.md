# HomePod for Windows

స్థానిక Wi-Fi ద్వారా Windows PC సిస్టమ్ ఆడియోను (Spotify, బ్రౌజర్‌లు, గేమ్‌లు, Discord మొదలైనవి) AirPlay/RAOP స్పీకర్లకు వైర్‌లెస్‌గా స్ట్రీమ్ చేసే తేలికైన, ఓపెన్-సోర్స్ Windows యాప్ (`HomePodForWindows.exe`).

🌐 **[వెబ్‌సైట్ & డౌన్‌లోడ్](https://ishanp8761.github.io/homepod-for-windows/)**

- **క్లౌడ్ ఆధారితం కాదు, టెలిమెట్రీ లేదు, ప్రకటనలు లేవు**
- **అదనపు రన్‌టైమ్‌లు అవసరం లేదు** (Electron, Node.js, Python, లేదా iTunes లేకుండా)
- **ఒకే నేటివ్ Windows ఫైల్** — Windows 11 లైట్/డార్క్ థీమ్ & సిస్టమ్ ట్రే

> **గమనిక:** "Apple", "HomePod", "HomePod mini", మరియు "AirPlay" Apple Inc. ట్రేడ్‌మార్క్‌లు. ఈ ప్రాజెక్ట్ స్వతంత్ర ఓపెన్-సోర్స్ సాఫ్ట్‌వేర్ మరియు **Apple Inc.తో అనుబంధం లేదు.**

---

## త్వరిత ప్రారంభం (3 దశలు)

1. [వెబ్‌సైట్](https://ishanp8761.github.io/homepod-for-windows/) లేదా [Releases](https://github.com/ishanp8761/homepod-for-windows/releases) నుండి **`HomePodForWindows.exe`** డౌన్‌లోడ్ చేయండి.
2. మీ స్పీకర్ ఉన్న Wi-Fi నెట్‌వర్క్‌లో దాన్ని తెరవండి.
3. **Speakers** ట్యాబ్‌లో మీ స్పీకర్‌ను ఎంచుకుని **Connect** క్లిక్ చేయండి.

సహాయం కావాలా? [FAQ](FAQ.md) చూడండి.

---

## ప్రోటోకాల్ అనుకూలత (AirPlay / RAOP)

`v1.5.0` డ్యూయల్ **AirPlay 2 + AirPlay 1 (RAOP)** ఆర్కిటెక్చర్‌ను ఆటోమేటిక్ ఫాల్‌బ్యాక్‌తో, స్లీప్/వేక్ రికవరీ, ప్రతి-యాప్ ఆడియో రూటింగ్ మరియు వాల్యూమ్/మీడియా కీ సింక్‌తో అందిస్తుంది.

| పరికరం | ప్రోటోకాల్ | v1.5.0 స్థితి |
| --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | మద్దతు ఉంది |
| **AirPort Express** / AirPlay 1 స్పీకర్లు | RAOP (AirPlay 1) | మద్దతు ఉంది |
| **OwnTone / AirPlay 1 రిసీవర్లు** | RAOP (AirPlay 1) | మద్దతు ఉంది |
| **Apple HomePod / HomePod mini** | AirPlay 2 (HAP / FairPlay) | **పరిమితం** |

---

## లైసెన్స్

MIT లైసెన్స్ — [LICENSE](../LICENSE) మరియు [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) చూడండి.
