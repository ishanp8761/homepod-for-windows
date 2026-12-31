# HomePod for Windows — Linux Guide

> **Status:** Experimental v2 foundation (`x86_64-unknown-linux-gnu`).

## Requirements

- 64-bit Linux (`x86_64-unknown-linux-gnu`)
- Rust `1.80+` toolchain (to build from source)
- PipeWire (recommended) or PulseAudio
- System development headers for `eframe`, `tray-icon`, and `global-hotkey` (Debian/Ubuntu):
  ```bash
  sudo apt-get install libglib2.0-dev libgtk-3-dev libatk1.0-dev libpango1.0-dev libgdk-pixbuf-2.0-dev libcairo2-dev libsoup-3.0-dev libxdo-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev
  ```

## Build from Source

Linux builds cleanly with `cargo clippy --all-targets -- -D warnings` (Windows-only imports and registry constants are `#[cfg(target_os = "windows")]`-gated).

```bash
cargo build --release --target x86_64-unknown-linux-gnu
```

## Install Locally (`install.sh`)

```bash
./installer/linux/install.sh
```

Installs the binary to `~/.local/bin/HomePodForWindows` and adds the `.desktop` entry to `~/.local/share/applications/`.

## Build a `.deb` Package

```bash
./installer/linux/build-deb.sh
```

## Build an `AppImage`

```bash
./installer/linux/build-appimage.sh
```

Uses `appimagetool` when installed; otherwise prepares `dist/HomePodForWindows.AppDir`. Both `build-deb.sh` and `build-appimage.sh` strictly validate `VERSION` strings (`[0-9A-Za-z._~+-]+`, no `..`), and `install.sh` verifies both the binary and `.desktop` file before installing.

## Audio Backend Notes

The Linux platform helper checks `PIPEWIRE_RUNTIME_DIR` first (PipeWire) and falls back to `PULSE_SERVER` (PulseAudio). The non-Windows audio fallback loop paces packets by exact target sample rate (`44.1` / `48 kHz`) to avoid buffer underruns.

## Configuration Path

Settings are stored locally under `~/.config/HomePodForWindows/config.toml` with zero telemetry.

## Uninstall

```bash
rm -f ~/.local/bin/HomePodForWindows ~/.local/share/applications/homepod-for-windows.desktop
```

## Troubleshooting

- Ensure your PC and AirPlay/RAOP speaker share the same local Wi-Fi network.
- Allow inbound UDP `5353` (mDNS) if a local firewall (`ufw`/`firewalld`) is active.
- Modern HomePod / AirPlay 2 firmware may reject unauthenticated RAOP with `403 Forbidden`.

## Translations

[ar](LINUX.ar.md) · [cs](LINUX.cs.md) · [de](LINUX.de.md) · [es](LINUX.es.md) · [fr](LINUX.fr.md) · [hi](LINUX.hi.md) · [it](LINUX.it.md) · [ja](LINUX.ja.md) · [ko](LINUX.ko.md) · [nl](LINUX.nl.md) · [pl](LINUX.pl.md) · [pt](LINUX.pt.md) · [ru](LINUX.ru.md) · [tr](LINUX.tr.md) · [zh-CN](LINUX.zh-CN.md)

## 130-Language Linux Guides
[العربية](LINUX.ar.md) · [Čeština](LINUX.cs.md) · [Deutsch](LINUX.de.md) · [Español](LINUX.es.md) · [Français](LINUX.fr.md) · [हिन्दी](LINUX.hi.md) · [Bahasa Indonesia](LINUX.id.md) · [Italiano](LINUX.it.md) · [日本語](LINUX.ja.md) · [한국어](LINUX.ko.md) · [Nederlands](LINUX.nl.md) · [Polski](LINUX.pl.md) · [Português](LINUX.pt.md) · [Русский](LINUX.ru.md) · [Svenska](LINUX.sv.md) · [తెలుగు](LINUX.te.md) · [Türkçe](LINUX.tr.md) · [Українська](LINUX.uk.md) · [Tiếng Việt](LINUX.vi.md) · [简体中文](LINUX.zh-CN.md) · [Afrikaans](LINUX.af.md) · [አማርኛ](LINUX.am.md) · [Azərbaycan](LINUX.az.md) · [Български](LINUX.bg.md) · [বাংলা](LINUX.bn.md) · [Català](LINUX.ca.md) · [Dansk](LINUX.da.md) · [Ελληνικά](LINUX.el.md) · [Eesti](LINUX.et.md) · [فارسی](LINUX.fa.md) · [Suomi](LINUX.fi.md) · [Filipino](LINUX.fil.md) · [ગુજરાતી](LINUX.gu.md) · [Hausa](LINUX.ha.md) · [עברית](LINUX.he.md) · [Hrvatski](LINUX.hr.md) · [Magyar](LINUX.hu.md) · [ქართული](LINUX.ka.md) · [Қазақша](LINUX.kk.md) · [ខ្មែរ](LINUX.km.md) · [ಕನ್ನಡ](LINUX.kn.md) · [Lietuvių](LINUX.lt.md) · [Latviešu](LINUX.lv.md) · [മലയാളം](LINUX.ml.md) · [मराठी](LINUX.mr.md) · [Bahasa Melayu](LINUX.ms.md) · [မြန်မာ](LINUX.my.md) · [नेपाली](LINUX.ne.md) · [Norsk](LINUX.no.md) · [ਪੰਜਾਬੀ](LINUX.pa.md) · [Română](LINUX.ro.md) · [සිංහල](LINUX.si.md) · [Slovenčina](LINUX.sk.md) · [Slovenščina](LINUX.sl.md) · [Српски](LINUX.sr.md) · [Kiswahili](LINUX.sw.md) · [ไทย](LINUX.th.md) · [اردو](LINUX.ur.md) · [Oʻzbekcha](LINUX.uz.md) · [繁體中文](LINUX.zh-TW.md) · [অসমীয়া](LINUX.as.md) · [Беларуская](LINUX.be.md) · [Bosanski](LINUX.bs.md) · [Cebuano](LINUX.ceb.md) · [کوردیی ناوەندی](LINUX.ckb.md) · [Cymraeg](LINUX.cy.md) · [Esperanto](LINUX.eo.md) · [Euskara](LINUX.eu.md) · [Frysk](LINUX.fy.md) · [Gaeilge](LINUX.ga.md) · [Gàidhlig](LINUX.gd.md) · [Galego](LINUX.gl.md) · [ʻŌlelo Hawaiʻi](LINUX.haw.md) · [Hmoob](LINUX.hmn.md) · [Kreyòl ayisyen](LINUX.ht.md) · [Հայերեն](LINUX.hy.md) · [Igbo](LINUX.ig.md) · [Íslenska](LINUX.is.md) · [Basa Jawa](LINUX.jw.md) · [Кыргызча](LINUX.ky.md) · [Latina](LINUX.la.md) · [Lëtzebuergesch](LINUX.lb.md) · [ລາວ](LINUX.lo.md) · [Malagasy](LINUX.mg.md) · [Te Reo Māori](LINUX.mi.md) · [Македонски](LINUX.mk.md) · [Монгол](LINUX.mn.md) · [Malti](LINUX.mt.md) · [Chichewa](LINUX.ny.md) · [ଓଡ଼ିଆ](LINUX.or.md) · [پښتو](LINUX.ps.md) · [Kinyarwanda](LINUX.rw.md) · [سنڌي](LINUX.sd.md) · [chiShona](LINUX.sn.md) · [Soomaali](LINUX.so.md) · [Shqip](LINUX.sq.md) · [Basa Sunda](LINUX.su.md) · [Тоҷикӣ](LINUX.tg.md) · [Yorùbá](LINUX.yo.md) · [isiZulu](LINUX.zu.md) · [Aymar aru](LINUX.ay.md) · [भोजपुरी](LINUX.bho.md) · [Bamanankan](LINUX.bm.md) · [Corsu](LINUX.co.md) · [डोगरी](LINUX.doi.md) · [ދިވެހި](LINUX.dv.md) · [Eʋegbe](LINUX.ee.md) · [Avañe'ẽ](LINUX.gn.md) · [कोंकणी](LINUX.gom.md) · [Ilokano](LINUX.ilo.md) · [Krio](LINUX.kri.md) · [Kurdî](LINUX.ku.md) · [Luganda](LINUX.lg.md) · [Lingála](LINUX.ln.md) · [Mizo ṭawng](LINUX.lus.md) · [मैथिली](LINUX.mai.md) · [ꯃꯩꯇꯩꯂꯣꯟ](LINUX.mni-Mtei.md) · [Sepedi](LINUX.nso.md) · [Afaan Oromoo](LINUX.om.md) · [Runasimi](LINUX.qu.md) · [संस्कृतम्](LINUX.sa.md) · [Gagana Sāmoa](LINUX.sm.md) · [Sesotho](LINUX.st.md) · [ትግርኛ](LINUX.ti.md) · [Türkmençe](LINUX.tk.md) · [Xitsonga](LINUX.ts.md) · [Татарча](LINUX.tt.md) · [ئۇيغۇرچە](LINUX.ug.md) · [isiXhosa](LINUX.xh.md) · [ייִדיש](LINUX.yi.md)
