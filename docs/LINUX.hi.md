# HomePod for Windows — Linux गाइड

प्रयोगात्मक v2 आधार (`x86_64-unknown-linux-gnu`)। पूर्ण कमांड के लिए [docs/LINUX.md](LINUX.md) देखें।

- `./installer/linux/install.sh` से इंस्टॉल करें, `build-deb.sh` से `.deb` बनाएँ, और `build-appimage.sh` से `AppImage`।
- Config: `~/.config/HomePodForWindows/config.toml`
- Debian/Ubuntu पर स्रोत से बनाने के लिए GTK/X11 डेव पैकेज (`libgtk-3-dev`, `libxdo-dev` आदि — `docs/LINUX.md` देखें) आवश्यक हैं। Linux बिल्ड `clippy -D warnings` के साथ साफ पास होता है।
- `build-deb.sh` और `build-appimage.sh` `VERSION` की सख्त जाँच करते हैं, और फ़ॉलबैक ऑडियो लूप सटीक सैंपल रेट (`44.1`/`48 kHz`) के अनुसार पैकेट भेजता है।
