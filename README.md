# Astro Explorer

100% offline cross-platform Vedic astrology suite written in Rust (`eframe` / `egui`).

## Features
- Classic Entry Screen with offline city atlas (85+ Indian & global cities) and instant profile saving
- 28-topic navigation ribbon covering Lagna, all 16 Shodashvargas (`D1`–`D60`), Bhava & Chalit, Upagrahas, Bhinnashtakvarga & Sarvashtakavarga (`SAV = 337`), Panchadha Maitri, 3-ring Sudarshan Chakra, Chara Karakas, Sade Sati, Shadbala, Conjunctions, Vimshottari/Tribhagi/Yogini Dashas, Yogas, KP & Jaimini systems, animated Visual Transits, Ashtakoota Marriage Matching (`/36`), and Varshaphal
- Authentic **North Indian**, **South Indian**, and **East Indian** chart styles
- Native **English**, **Hindi (`हिन्दी`)**, and **Bengali (`বাংলা`)** UI with bundled OFL **Noto Serif Bold / Noto Sans / Noto Sans SemiBold / Devanagari / Bengali** fonts
- Customizable **Astrologer branding, details & own photo/logo watermark** across app, PDF, and HTML/SVG exports
- **6-page vector PDF export** with interactive page/section selection
- Clean `.JKD` / `.JKP` / `.MDB` / `.JSON` database import/export with native OS file dialogs

## Automated Installers (GitHub Actions)
Every push to `main` (or tag `v*`) builds native installers for:
- **Linux (`amd64`):** `.deb` & portable `.tar.gz`
- **Windows (`x64`):** NSIS `Setup.exe` & portable `.zip`
- **macOS (`arm64`):** `.dmg` & `.app.zip`
- **Android (`arm64` & `x86_64`):** `.apk` (for Android phones, tablets & Chromebooks)
