# 321 Wiejska — aplikacja desktopowa

Projekt zawiera wersję desktopową strony `321Wiejska`, przygotowaną w Tauri 2.

## Wymagania

- Node.js 20 lub nowszy
- Rust (instalacja przez [rustup](https://rustup.rs/))
- macOS: narzędzia Xcode Command Line Tools (`xcode-select --install`)
- Windows: Microsoft C++ Build Tools oraz WebView2 Runtime

## Uruchamianie

```bash
npm install
npm run desktop:dev
```

## Budowanie instalatorów

```bash
npm run desktop:build
```

Na macOS powstanie plik `.dmg`, a na Windows instalator `.msi` i `.exe` (NSIS).
Artefakty Tauri zapisuje w `src-tauri/target/release/bundle/`.

Instalatory buduje się na docelowym systemie: macOS na macOS, a Windows na Windows (najprościej w GitHub Actions lub na osobnej maszynie).

Repozytorium zawiera też workflow `.github/workflows/desktop-release.yml`. Można go uruchomić ręcznie w zakładce **Actions** albo przez wypchnięcie tagu, np. `v1.0.0`; zapisze gotowe instalatory jako artefakty zadania.

## Dane

Aplikacja zachowuje aktualne zachowanie strony: dane posłów i głosowań są pobierane z publicznego API Sejmu, więc do ich odświeżania potrzebuje dostępu do internetu.
