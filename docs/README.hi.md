# HomePod for Windows

शुद्ध Rust में बना मुफ़्त, ओपन-सोर्स Windows ऐप (`HomePodForWindows.exe`) जो PC ऑडियो को Wi-Fi से AirPlay/RAOP स्पीकर पर स्ट्रीम करता है। कोई क्लाउड, टेलीमेट्री या अतिरिक्त रनटाइम नहीं।

🌐 **[वेबसाइट और डाउनलोड](https://ishanp8761.github.io/homepod-for-windows/)**

> **अस्वीकरण:** "Apple", "HomePod" और "AirPlay" Apple Inc. के ट्रेडमार्क हैं। यह स्वतंत्र प्रोजेक्ट है।

## त्वरित शुरुआत
1. [Releases](https://github.com/ishanp8761/homepod-for-windows/releases) से `HomePodForWindows.exe` डाउनलोड करें।
2. अपने स्पीकर वाले ही Wi-Fi पर खोलें।
3. **Speakers** में स्पीकर चुनें और **Connect** दबाएँ।

## संगतता (`v1.5.0`)
- **समर्थित:** Shairport Sync, AirPort Express, OwnTone और AirPlay 1 (RAOP) स्पीकर।
- **सीमित:** Apple HomePod (OS 14–18+) RAOP को `403 Forbidden` से रोक सकता है (ऑटो फ़ॉलबैक के साथ डुअल AirPlay 2 + 1)।
- **फ़ीचर:** स्लीप/वेक रिकवरी, प्रति-ऐप ऑडियो रूटिंग और वॉल्यूమ్/मीडिया की सिंक।

## लाइसेंस
MIT लाइसेंस — [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## नई सुविधाएँ (DSP, सिंक और ऑटोमेशन)
- **ज़ीरो-एलोकेशन रियल-टाइम DSP**: 5-बैंड बायक्वाड EQ, L/R बैलेंस, नाइट मोड (DRC) और Mid/Side स्टीरियो वाइडनिंग।
- **स्मार्ट वॉइस डकिंग**: Zoom, Teams या Discord कॉल के दौरान संगीत की आवाज़ अपने आप कम करता है।
- **अडैप्टिव वाई-फाई जिटर बफ़र (100–3000 ms)** और PTP पोर्ट स्थिरांक (UDP 319/320)।
- **सेल्फ-हीलिंग ऑटो-रीकनेक्ट और ऑटो-स्टैंडबाय** (30 सेकंड की शांति के बाद), DACP पार्सर और CLI फ़्लैग (`--connect`, `--daemon`)।
